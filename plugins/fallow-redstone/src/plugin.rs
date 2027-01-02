//! The plugin `fallow:redstone`, which this package and `plugins/fallow` compile.

use orewyn::blocks::{BlockUse, ItemCost, Level, Side, Strike, StrikeOutcome};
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

    #[orewyn::removed]
    fn removed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, old: BlockState) {
        self.rules.removed(ctx, level, at, old);
    }

    #[orewyn::use_block]
    fn used(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        used: BlockUse,
        item: &str,
    ) -> Option<ItemCost> {
        let taken = self.rules.use_block(ctx, level, at, used, item);
        taken.then_some(ItemCost::Keep)
    }

    #[orewyn::block_event]
    fn event(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, id: u8, param: u8) {
        self.rules.block_event(ctx, level, at, id, param);
    }

    #[orewyn::struck]
    fn struck(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        strike: &Strike,
    ) -> StrikeOutcome {
        if self.rules.struck(ctx, level, at, strike) {
            StrikeOutcome::Rang
        } else {
            StrikeOutcome::Nothing
        }
    }

    #[orewyn::entity_inside]
    fn touched(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.rules.entity_inside(ctx, level, at);
    }
}
