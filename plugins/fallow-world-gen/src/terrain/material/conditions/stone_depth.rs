//! `stone_depth`: how far a block is from the open air above or below the stone.

use crate::math::java;
use crate::terrain::material::{ConditionEvaluator, MaterialCondition, MaterialContext};
use alloc::boxed::Box;

/// `stone_depth`.
#[derive(Clone, Copy)]
pub struct StoneDepth {
    /// Added to the allowed depth.
    pub offset: i32,
    /// Whether the column's surface depth is added.
    pub add_surface_depth: bool,
    /// The range of the secondary surface noise that is added, 0 for none.
    pub secondary_depth_range: i32,
    /// `ceiling` measures the stone below, `floor` the stone above.
    pub ceiling: bool,
}

impl MaterialCondition for StoneDepth {
    fn compile(&self, _ctx: &mut MaterialContext) -> Box<dyn ConditionEvaluator> {
        Box::new(*self)
    }
}

impl ConditionEvaluator for StoneDepth {
    fn test(&mut self, ctx: &MaterialContext) -> bool {
        // Cheaper than a cache, and no evaluator is shared between rules.
        let stone = if self.ceiling {
            ctx.stone_depth_below()
        } else {
            ctx.stone_depth_above()
        };
        let surface = if self.add_surface_depth {
            ctx.surface_depth()
        } else {
            0
        };
        let secondary = if self.secondary_depth_range == 0 {
            0
        } else {
            // `secondary` mapped from -1..1 to 0..`secondary_depth_range`, truncated.
            let alpha = (ctx.surface_secondary() - -1.0) / (1.0 - -1.0);
            java::d2i(0.0 + alpha * (f64::from(self.secondary_depth_range) - 0.0))
        };
        stone <= 1 + self.offset + surface + secondary
    }
}
