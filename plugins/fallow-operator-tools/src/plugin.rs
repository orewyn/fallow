//! The plugin `fallow:operator-tools`, which this package and `plugins/fallow` compile.

use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:operator-tools")]
#[derive(Default)]
pub(crate) struct OperatorTools {
    rules: fallow_operator_tools::OperatorTools,
}

#[orewyn::handlers(id = "fallow:operator-tools")]
impl OperatorTools {
    #[orewyn::on("orewyn:player/dig")]
    fn dig(&mut self, _ctx: &mut Ctx, event: &PlayerDig) -> Decisions<PlayerDig> {
        if self.rules.dig(event) {
            Decisions::new().cancel()
        } else {
            Decisions::new()
        }
    }

    #[orewyn::on("orewyn:player/use-on-block")]
    fn click(&mut self, ctx: &mut Ctx, event: &PlayerUseOnBlock) -> Decisions<PlayerUseOnBlock> {
        if self.rules.use_on_block(ctx, event) {
            Decisions::new().cancel()
        } else {
            Decisions::new()
        }
    }

    #[orewyn::on("orewyn:player/use-item-on-block")]
    fn stick(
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
