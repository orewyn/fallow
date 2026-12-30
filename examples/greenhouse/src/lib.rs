//! A plugin whose lapis block gives a dose of bone meal to what stands on it. It links the rules
//! of `fallow:growth` as a library, so it works with or without that plugin.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use fallow_growth::Growth;
use orewyn::blocks::{BlockUse, ItemCost, Level};
use orewyn::prelude::*;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct Greenhouse {
    /// Keeps the vanilla data that it read, for the next dose.
    growth: Growth,
}

#[orewyn::handlers]
impl Greenhouse {
    #[orewyn::use_block]
    fn feed(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        _used: BlockUse,
        _item: &str,
    ) -> Option<ItemCost> {
        let took = {
            self.growth
                .bone_meal(ctx, level, BlockPos::new(at.x, at.y + 1, at.z))
        };
        took.then_some(ItemCost::Keep)
    }
}
