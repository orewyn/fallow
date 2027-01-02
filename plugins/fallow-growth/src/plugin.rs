//! The plugin `fallow:growth`, which this package and `plugins/fallow` compile.

use orewyn::blocks::Side;
use orewyn::blocks::{BlockUse, Falls, ItemCost, Level, Strike, StrikeOutcome};
use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:growth")]
#[derive(Default)]
pub(crate) struct Growth {
    rules: fallow_growth::Growth,
    shears: fallow_growth::Shears,
}

#[orewyn::handlers(id = "fallow:growth")]
impl Growth {
    #[orewyn::struck]
    #[allow(clippy::unused_self, reason = "a handler is a method of the plugin")]
    fn hit(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        strike: &Strike,
    ) -> StrikeOutcome {
        fallow_growth::struck(ctx, level, at, strike)
    }

    #[orewyn::use_block]
    #[allow(clippy::unused_self, reason = "a handler is a method of the plugin")]
    fn click(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        used: BlockUse,
        item: &str,
    ) -> Option<ItemCost> {
        fallow_growth::pick(ctx, level, at, &used, item).unwrap_or_else(|e| {
            ctx.warn(format!("could not pick berries: {e}"));
            None
        })
    }

    #[orewyn::on("orewyn:player/use-item-on-block")]
    fn shear(
        &mut self,
        ctx: &mut Ctx,
        event: &PlayerUseItemOnBlock,
    ) -> Decisions<PlayerUseItemOnBlock> {
        match self.shears.use_item_on_block(ctx, event) {
            Some(cost) => Decisions::new().take(cost),
            None => Decisions::new(),
        }
    }

    #[orewyn::tick]
    fn act(&mut self, ctx: &mut Ctx) {
        self.shears.tick(ctx);
    }

    #[orewyn::random_tick]
    fn grow(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.rules.random_tick(ctx, level, at);
    }

    #[orewyn::weather_tick]
    fn weather(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, falls: Falls) {
        self.rules.weather_tick(ctx, level, at, falls);
    }

    #[orewyn::scheduled_tick]
    fn due(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.rules.scheduled_tick(ctx, level, at);
    }

    #[orewyn::shape_changed]
    fn beside(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, _side: Side) {
        self.rules.shape_changed(ctx, level, at);
    }

    #[orewyn::placed]
    fn set(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, _old: BlockState) {
        self.rules.placed(ctx, level, at);
    }

    #[orewyn::stepped_on]
    fn step(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        who: &HitTarget,
        sneaking: bool,
    ) {
        self.rules.stepped_on(ctx, level, at, who, sneaking);
    }

    #[orewyn::fallen_on]
    fn land(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        who: &HitTarget,
        fallen: f64,
    ) {
        self.rules.fallen_on(ctx, level, at, who, fallen);
    }

    #[orewyn::grow_tree]
    fn tree(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> bool {
        self.rules.grow_tree(ctx, level, at)
    }

    #[orewyn::bone_meal]
    fn meal(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> bool {
        self.rules.bone_meal(ctx, level, at)
    }
}
