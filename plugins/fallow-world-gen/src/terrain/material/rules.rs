//! The generic rules: `block`, `sequence` and `condition`. They compile into one flat
//! [`Program`] rather than a tree of evaluators, so that a block costs no walk down the tree.

use super::{ConditionEvaluator, MaterialCondition, MaterialContext, MaterialRule, RuleEvaluator};
use crate::terrain::Block;
use alloc::boxed::Box;
use alloc::vec::Vec;

/// `block`: always this state.
pub struct BlockRule(pub Block);

impl MaterialRule for BlockRule {
    fn compile(&self, _ctx: &mut MaterialContext) -> Box<dyn RuleEvaluator> {
        Box::new(Program(vec![Op::Block(self.0)]))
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
struct Program(Vec<Op>);

impl RuleEvaluator for Program {
    fn try_apply(&mut self, ctx: &MaterialContext, x: i32, y: i32, z: i32) -> Option<Block> {
        let mut ops = self.0.iter_mut();
        while let Some(op) = ops.next() {
            match op {
                Op::Test { condition, body } => {
                    if !condition.test(ctx) && *body > 0 {
                        ops.nth(*body - 1);
                    }
                }
                Op::Block(block) => return Some(*block),
                Op::Rule(rule) => {
                    if let Some(block) = rule.try_apply(ctx, x, y, z) {
                        return Some(block);
                    }
                }
            }
        }
        None
    }

    fn take_ops(&mut self) -> Option<Vec<Op>> {
        Some(core::mem::take(&mut self.0))
    }
}

/// The evaluator of a rule that can give no block in this chunk. The rules around it
/// compile without it.
pub(super) fn nothing() -> Box<dyn RuleEvaluator> {
    Box::new(Program(Vec::new()))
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
        Box::new(Program(ops.collect()))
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
                Box::new(Program(then_run))
            }
        }
    }
}
