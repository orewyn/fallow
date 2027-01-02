//! The plugin `fallow:block-uses`, which this package and `plugins/fallow` compile.

use orewyn::blocks::{BlockUse, Dispense, ItemCost, Level};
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
        self.rules
            .use_block(ctx, level, at, &used, item)
            .unwrap_or_else(|e| {
                ctx.warn(format!("could not use a block: {e}"));
                None
            })
    }

    #[orewyn::composted]
    #[expect(clippy::unused_self, reason = "a handler is a method")]
    fn composted(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        item: &str,
    ) -> bool {
        fallow_block_uses::feed_composter(ctx, level, at, item).unwrap_or_else(|e| {
            ctx.warn(format!("could not feed a composter: {e}"));
            false
        })
    }

    #[orewyn::placed]
    #[expect(clippy::unused_self, reason = "a handler is a method")]
    fn placed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, _old: BlockState) {
        if let Err(e) = fallow_block_uses::composter_placed(ctx, level, at) {
            ctx.warn(format!("could not fill a composter: {e}"));
        }
    }

    #[orewyn::scheduled_tick]
    #[expect(clippy::unused_self, reason = "a handler is a method")]
    fn ripen(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        if let Err(e) = fallow_block_uses::ripen_composter(ctx, level, at) {
            ctx.warn(format!("could not ripen a composter: {e}"));
        }
    }

    #[orewyn::dispensed]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn dispense(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        _facing: u8,
        item: &str,
    ) -> Option<Dispense> {
        fallow_block_uses::dispense_mud(ctx, level, at, item).unwrap_or_else(|e| {
            ctx.warn(format!("could not make mud for a dispenser: {e}"));
            None
        })
    }

    #[orewyn::on("orewyn:player/dig")]
    fn punch(&mut self, ctx: &mut Ctx, event: &PlayerDig) -> Decisions<PlayerDig> {
        if self.rules.dig(ctx, event) {
            Decisions::new().cancel()
        } else {
            Decisions::new()
        }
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
}
