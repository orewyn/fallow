//! `vertical_gradient`: true below one Y, false above another, random in between.

use crate::random::{PositionalFactory, RandomSource, WorldFactory};
use crate::terrain::material::{ConditionEvaluator, MaterialCondition, MaterialContext};
use alloc::boxed::Box;
use alloc::vec::Vec;

/// `vertical_gradient`.
#[derive(Clone, Copy)]
pub struct VerticalGradient {
    /// The Y at and below which the condition is true.
    pub true_at_and_below: i32,
    /// The Y at and above which the condition is false.
    pub false_at_and_above: i32,
    /// The random factory of `random_name`.
    pub factory: WorldFactory,
}

impl MaterialCondition for VerticalGradient {
    fn compile(&self, _ctx: &mut MaterialContext) -> Box<dyn ConditionEvaluator> {
        Box::new(*self)
    }
}

impl ConditionEvaluator for VerticalGradient {
    fn deep(&self, (lo, hi): (i32, i32)) -> Option<bool> {
        let (all, none) = (
            hi <= self.true_at_and_below,
            lo > self.true_at_and_below && lo >= self.false_at_and_above,
        );
        (all || none).then_some(all)
    }

    fn deep_edges(&self, edges: &mut Vec<i32>) {
        edges.extend([
            self.true_at_and_below.saturating_add(1),
            self.false_at_and_above,
        ]);
    }

    fn test(&mut self, ctx: &MaterialContext) -> bool {
        // Most blocks are outside the gradient and need two comparisons only, so the answer
        // is not cached: no evaluator is shared between rules.
        let y = ctx.block_y();
        if y <= self.true_at_and_below {
            return true;
        }
        if y >= self.false_at_and_above {
            return false;
        }
        // Mapping `y` from `trueAt..falseAt` to `1.0..0.0` is `lerp(inverseLerp(...), 1.0, 0.0)`.
        let alpha = (f64::from(y) - f64::from(self.true_at_and_below))
            / (f64::from(self.false_at_and_above) - f64::from(self.true_at_and_below));
        let probability = 1.0 + alpha * (0.0 - 1.0);
        let mut random = self.factory.at(ctx.block_x(), y, ctx.block_z());
        f64::from(random.next_float()) < probability
    }
}
