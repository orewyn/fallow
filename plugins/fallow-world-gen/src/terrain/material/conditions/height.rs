//! The conditions that compare the block's Y with a level.

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::terrain::material::{ConditionEvaluator, MaterialCondition, MaterialContext};

/// `y_above`: the block, plus the stone depth when asked, is at or above an anchor plus a
/// multiple of the surface depth.
pub struct YAbove {
    /// The anchor, resolved to a Y.
    pub anchor_y: i32,
    /// The multiple of the surface depth that is added.
    pub surface_depth_multiplier: i32,
    /// Whether the stone depth above counts.
    pub add_stone_depth: bool,
}

impl MaterialCondition for YAbove {
    fn compile(&self, _ctx: &mut MaterialContext) -> Box<dyn ConditionEvaluator> {
        Box::new(YEval {
            anchor_y: self.anchor_y,
            multiplier: self.surface_depth_multiplier,
            add_stone_depth: self.add_stone_depth,
        })
    }
}

struct YEval {
    anchor_y: i32,
    multiplier: i32,
    add_stone_depth: bool,
}

impl YEval {
    fn depends_on_y_alone(&self) -> bool {
        !self.add_stone_depth && self.multiplier == 0
    }
}

// Cheap and deterministic, and no evaluator is shared between rules: nothing is cached.
impl ConditionEvaluator for YEval {
    fn test(&mut self, ctx: &MaterialContext) -> bool {
        let stone = if self.add_stone_depth {
            ctx.stone_depth_above()
        } else {
            0
        };
        ctx.block_y() + stone >= self.anchor_y + ctx.surface_depth() * self.multiplier
    }

    fn deep(&self, (lo, hi): (i32, i32)) -> Option<bool> {
        if !self.depends_on_y_alone() {
            return None;
        }
        let (all, none) = (lo >= self.anchor_y, hi < self.anchor_y);
        (all || none).then_some(all)
    }

    fn deep_edges(&self, edges: &mut Vec<i32>) {
        if self.depends_on_y_alone() {
            edges.push(self.anchor_y);
        }
    }
}

/// `water`: the block is not under water deeper than the offset allows.
pub struct Water {
    /// Blocks added to the water height.
    pub offset: i32,
    /// The multiple of the surface depth that is added.
    pub surface_depth_multiplier: i32,
    /// Whether the stone depth above counts.
    pub add_stone_depth: bool,
}

impl MaterialCondition for Water {
    fn compile(&self, _ctx: &mut MaterialContext) -> Box<dyn ConditionEvaluator> {
        Box::new(WaterEval {
            offset: self.offset,
            multiplier: self.surface_depth_multiplier,
            add_stone_depth: self.add_stone_depth,
        })
    }
}

struct WaterEval {
    offset: i32,
    multiplier: i32,
    add_stone_depth: bool,
}

impl ConditionEvaluator for WaterEval {
    fn test(&mut self, ctx: &MaterialContext) -> bool {
        let stone = if self.add_stone_depth {
            ctx.stone_depth_above()
        } else {
            0
        };
        ctx.water_height() == i32::MIN
            || ctx.block_y() + stone
                >= ctx.water_height() + self.offset + ctx.surface_depth() * self.multiplier
    }
}
