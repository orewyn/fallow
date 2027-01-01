//! The plugin `fallow:copper`, which this package and `plugins/fallow` compile.

use orewyn::blocks::{BlockUse, Dispense, ItemCost, Level};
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

    #[orewyn::on("orewyn:player/use-item-on-block")]
    fn tool(
        &mut self,
        ctx: &mut Ctx,
        event: &PlayerUseItemOnBlock,
    ) -> Decisions<PlayerUseItemOnBlock> {
        match self.rules.use_item_on_block(ctx, event) {
            Some(cost) => Decisions::new().take(cost),
            None => Decisions::new(),
        }
    }

    #[orewyn::tick]
    fn act(&mut self, ctx: &mut Ctx) {
        self.rules.tick(ctx);
    }

    #[orewyn::dispensed]
    fn dispense(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        _facing: u8,
        item: &str,
    ) -> Option<Dispense> {
        self.rules.dispensed(ctx, level, at, item)
    }

    #[orewyn::lightning_struck]
    fn struck(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> bool {
        self.rules.lightning_struck(ctx, level, at)
    }
}
