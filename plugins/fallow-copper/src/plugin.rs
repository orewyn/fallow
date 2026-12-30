//! The plugin `fallow:copper`, which this package and `plugins/fallow` compile.

use orewyn::blocks::{BlockUse, ItemCost, Level};
use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:copper")]
#[derive(Default)]
pub(crate) struct Copper {
    rules: fallow_copper::Copper,
}

#[orewyn::handlers(id = "fallow:copper")]
impl Copper {
    #[orewyn::random_tick]
    fn age(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.rules.random_tick(ctx, level, at);
    }

    #[orewyn::use_block]
    fn statue(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        _used: BlockUse,
        item: &str,
    ) -> Option<ItemCost> {
        self.rules.use_block(ctx, level, at, item)
    }
}
