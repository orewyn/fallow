//! The plugin `fallow:growth`, which this package and `plugins/fallow` compile.

use orewyn::blocks::ItemCost;
use orewyn::blocks::{Level, Strike, StrikeOutcome};
use orewyn::chunks::behaviour::BONE_MEAL;
use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:growth")]
#[derive(Default)]
pub(crate) struct Growth {
    rules: fallow_growth::Growth,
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

    #[orewyn::random_tick]
    fn grow(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.rules.random_tick(ctx, level, at);
    }

    #[orewyn::scheduled_tick]
    fn due(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.rules.scheduled_tick(ctx, level, at);
    }

    #[orewyn::shape_changed]
    fn beside(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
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
        _fallen: f64,
    ) {
        self.rules.fallen_on(ctx, level, at, who);
    }

    #[orewyn::grow_tree]
    fn tree(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> bool {
        self.rules.grow_tree(ctx, level, at)
    }

    #[orewyn::use_block]
    fn meal(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        used: orewyn::blocks::BlockUse,
        item: &str,
    ) -> Option<ItemCost> {
        let player = used.player;
        if item != "minecraft:bone_meal" || !self.rules.bone_meal(ctx, level, at) {
            return None;
        }
        // ponytail: taken also in creative. Upgrade path: ask the player's game mode.
        if let Err(e) = ctx.take_items(player, item, 1) {
            ctx.warn(format!("could not take the bone meal: {e}"));
        }
        if let Err(e) = level.effect(at, BONE_MEAL, 15) {
            ctx.warn(format!("could not show the bone meal: {e}"));
        }
        Some(ItemCost::Keep)
    }
}
