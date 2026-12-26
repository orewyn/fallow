//! The generic rules: `block`, `sequence` and `condition`. They compile into one flat
//! [`Program`] rather than a tree of evaluators, so that a block costs no walk down the tree.

use super::{ConditionEvaluator, MaterialCondition, MaterialContext, MaterialRule, RuleEvaluator};
use crate::terrain::Block;
use alloc::boxed::Box;
use alloc::vec::Vec;
use deep::Deep;

mod deep;

/// `block`: always this state.
pub struct BlockRule(pub Block);

impl MaterialRule for BlockRule {
    fn compile(&self, _ctx: &mut MaterialContext) -> Box<dyn RuleEvaluator> {
        Program::boxed(vec![Op::Block(self.0)])
    }
}

/// One step of a [`Program`].
pub enum Op {
    /// Leaves out the next `body` steps when the condition does not hold.
    Test {
        condition: Box<dyn ConditionEvaluator>,
        body: usize,
    },
    /// Always this state.
    Block(Block),
    /// A rule of its own, which may give no block.
    Rule(Box<dyn RuleEvaluator>),
}

/// The steps of a rule, run from the first until one gives a block.
struct Program {
    ops: Vec<Op>,
    /// The same for the blocks under the preliminary surface, made when one is first asked.
    deep: Option<Deep>,
}

impl Program {
    fn boxed(ops: Vec<Op>) -> Box<Self> {
        Box::new(Self { ops, deep: None })
    }
}

/// What one step says.
enum Flow {
    Next,
    /// Leave out this many steps.
    Skip(usize),
    Give(Block),
}

#[inline]
fn run(op: &mut Op, body: usize, ctx: &MaterialContext, at: [i32; 3]) -> Flow {
    match op {
        Op::Test { condition, .. } => {
            if !condition.test(ctx) && body > 0 {
                return Flow::Skip(body);
            }
        }
        Op::Block(block) => return Flow::Give(*block),
        Op::Rule(rule) => {
            if let Some(block) = rule.try_apply(ctx, at[0], at[1], at[2]) {
                return Flow::Give(block);
            }
        }
    }
    Flow::Next
}

impl RuleEvaluator for Program {
    fn try_apply(&mut self, ctx: &MaterialContext, x: i32, y: i32, z: i32) -> Option<Block> {
        // Under the preliminary surface a column stays under it, so what is known there is
        // not asked again.
        if ctx.block_y() < ctx.min_surface_level() {
            let ops = &mut self.ops;
            let deep = self.deep.get_or_insert_with(|| Deep::new(ops));
            let mut steps = deep.steps(ctx).iter();
            while let Some(step) = steps.next() {
                match run(&mut ops[step.at], step.body, ctx, [x, y, z]) {
                    Flow::Next => {}
                    Flow::Skip(body) => _ = steps.nth(body - 1),
                    Flow::Give(block) => return Some(block),
                }
            }
            return None;
        }
        let mut ops = self.ops.iter_mut();
        while let Some(op) = ops.next() {
            let body = match op {
                Op::Test { body, .. } => *body,
                _ => 0,
            };
            match run(op, body, ctx, [x, y, z]) {
                Flow::Next => {}
                Flow::Skip(body) => _ = ops.nth(body - 1),
                Flow::Give(block) => return Some(block),
            }
        }
        None
    }

    fn take_ops(&mut self) -> Option<Vec<Op>> {
        self.deep = None;
        Some(core::mem::take(&mut self.ops))
    }
}

/// The evaluator of a rule that can give no block in this chunk. The rules around it
/// compile without it.
pub(super) fn nothing() -> Box<dyn RuleEvaluator> {
    Program::boxed(Vec::new())
}

/// The steps of a compiled rule: a program's own, so that programs join without nesting.
fn ops_of(mut rule: Box<dyn RuleEvaluator>) -> Vec<Op> {
    rule.take_ops().unwrap_or_else(|| vec![Op::Rule(rule)])
}

/// `sequence`: the first rule that gives a block.
pub struct SequenceRule(pub Vec<Box<dyn MaterialRule>>);

impl MaterialRule for SequenceRule {
    fn compile(&self, ctx: &mut MaterialContext) -> Box<dyn RuleEvaluator> {
        let ops = self.0.iter().flat_map(|r| ops_of(r.compile(ctx)));
        Program::boxed(ops.collect())
    }
}

/// `condition`: the rule, when the condition holds.
pub struct ConditionRule {
    /// The condition (`if_true`).
    pub condition: Box<dyn MaterialCondition>,
    /// The rule (`then_run`).
    pub then_run: Box<dyn MaterialRule>,
}

impl MaterialRule for ConditionRule {
    fn compile(&self, ctx: &mut MaterialContext) -> Box<dyn RuleEvaluator> {
        let condition = self.condition.compile(ctx);
        match condition.constant() {
            Some(false) => nothing(),
            Some(true) => self.then_run.compile(ctx),
            None => {
                let mut then_run = ops_of(self.then_run.compile(ctx));
                // A rule that can give no block needs no test: conditions only read.
                if !then_run.is_empty() {
                    let body = then_run.len();
                    then_run.insert(0, Op::Test { condition, body });
                }
                Program::boxed(then_run)
            }
        }
    }
}
