//! The plugin `fallow:block-uses`, which this package and `plugins/fallow` compile.

use orewyn::blocks::{BlockUse, ItemCost, Level};
use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:block-uses")]
#[derive(Default)]
pub(crate) struct BlockUses {
    rules: fallow_block_uses::BlockUses,
}

#[orewyn::handlers(id = "fallow:block-uses")]
impl BlockUses {
    #[orewyn::use_block]
    fn click(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        used: BlockUse,
        item: &str,
    ) -> Option<ItemCost> {
        let took = {
            self.rules
                .use_block(ctx, level.world(), at, &used, item)
                .unwrap_or_else(|e| {
                    ctx.warn(format!("could not use a block: {e}"));
                    false
                })
        };
        took.then_some(ItemCost::Keep)
    }

    #[orewyn::on("orewyn:player/dig")]
    fn punch(&mut self, ctx: &mut Ctx, event: &PlayerDig) -> Decisions<PlayerDig> {
        if self.rules.dig(ctx, event) {
            Decisions::new().cancel()
        } else {
            Decisions::new()
        }
    }

    #[orewyn::tick]
    fn act(&mut self, ctx: &mut Ctx) {
        self.rules.tick(ctx);
    }
}
