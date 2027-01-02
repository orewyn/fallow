//! The plugin `fallow:redstone`, which this package and `plugins/fallow` compile.

use orewyn::blocks::ItemCost;
use orewyn::blocks::{Level, Side};
use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:redstone")]
#[derive(Default)]
pub(crate) struct Redstone {
    rules: fallow_redstone::Rules,
}

#[orewyn::handlers(id = "fallow:redstone")]
impl Redstone {
    #[orewyn::start]
    fn start(&mut self, _ctx: &mut Ctx) -> Result<(), Error> {
        self.rules.start()
    }

    #[orewyn::scheduled_tick]
    fn tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.rules.scheduled_tick(ctx, level, at);
    }

    #[orewyn::neighbour_changed]
    fn neighbour(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        source: BlockState,
    ) {
        self.rules.neighbour_changed(ctx, level, at, source);
    }

    #[orewyn::shape_changed]
    fn shape(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, side: Side) {
        self.rules.shape_changed(ctx, level, at, side);
    }

    #[orewyn::placed]
    fn placed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, old: BlockState) {
        self.rules.placed(ctx, level, at, old);
    }

    #[orewyn::on("orewyn:player/place-block")]
    fn placing(&mut self, _: &mut Ctx, event: &PlayerPlaceBlock) -> Decisions<PlayerPlaceBlock> {
        for update in &event.updates {
            self.rules.placing_by_hand(update.block);
        }
        Decisions::default()
    }

    #[orewyn::on("orewyn:player/break-block")]
    fn breaking(&mut self, _: &mut Ctx, event: &PlayerBreakBlock) -> Decisions<PlayerBreakBlock> {
        self.rules.breaking(&event.updates, event.tool.as_deref());
        Decisions::default()
    }

    #[orewyn::react("orewyn:player/dig")]
    fn digging(&mut self, ctx: &mut Ctx, dug: &Reaction<'_, PlayerDig>) {
        self.rules.dig(ctx, dug.event);
    }

    #[orewyn::visited]
    fn visited(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.rules.visited(ctx, level, at);
    }

    #[orewyn::random_tick]
    fn random_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.rules.random_tick(ctx, level, at);
    }

    #[orewyn::stepped_on]
    fn stepped_on(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        _who: &HitTarget,
        sneaking: bool,
    ) {
        self.rules.stepped_on(ctx, level, at, sneaking);
    }

    #[orewyn::struck]
    fn struck(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        strike: &orewyn::blocks::Strike,
    ) -> orewyn::blocks::StrikeOutcome {
        self.rules.struck(ctx, level, at, strike)
    }

    #[orewyn::block_entity_tick]
    fn block_entity_tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.rules.block_entity_tick(ctx, level, at);
    }

    #[orewyn::removed]
    fn removed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, old: BlockState) {
        self.rules.removed(ctx, level, at, old);
    }

    #[orewyn::block_event]
    fn happened(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, id: u8, param: u8) {
        self.rules.block_event(ctx, level, at, id, param);
    }

    #[orewyn::moving_tick]
    fn moving(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.rules.moving_tick(ctx, level, at);
    }

    #[orewyn::use_block]
    fn used(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        _used: orewyn::blocks::BlockUse,
        _item: &str,
    ) -> Option<ItemCost> {
        let taken = self.rules.use_block(ctx, level, at);
        taken.then_some(ItemCost::Keep)
    }

    #[orewyn::entity_inside]
    fn touched(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.rules.entity_inside(ctx, level, at);
    }
}
