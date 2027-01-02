//! The plugin `fallow:sculk`, which this package and `plugins/fallow` compile.

use orewyn::blocks::Level;
use orewyn::prelude::*;
use orewyn::vibrations::Heard;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:sculk")]
#[derive(Default)]
pub(crate) struct Sculk {
    sensors: fallow_sculk::Sensors,
}

/// A hook has nobody to answer to, so what failed is only logged.
fn logged(ctx: &mut Ctx, done: Result<(), Error>) {
    if let Err(error) = done {
        ctx.warn(format!("a sculk sensor failed: {error}"));
    }
}

#[orewyn::handlers(id = "fallow:sculk")]
impl Sculk {
    #[orewyn::block_entity_tick]
    fn tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        let done = self.sensors.tick(ctx, level, at);
        logged(ctx, done);
    }

    #[orewyn::heard]
    fn heard(&mut self, _ctx: &mut Ctx, heard: &[Heard]) {
        self.sensors.heard(heard);
    }

    #[orewyn::stepped_on]
    fn stepped_on(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        who: &HitTarget,
        _sneaking: bool,
    ) {
        let done = self.sensors.stepped_on(ctx, level, at, who);
        logged(ctx, done);
    }

    #[orewyn::scheduled_tick]
    fn advance(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        let done = self.sensors.advance(ctx, level, at);
        logged(ctx, done);
    }

    #[orewyn::removed]
    fn removed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, _old: BlockState) {
        let done = self.sensors.removed(ctx, level, at);
        logged(ctx, done);
    }

    #[orewyn::on_world("orewyn:world/chunk-unloaded")]
    fn unloaded(&mut self, ctx: &mut Ctx, event: &WorldEvent) {
        let done = self.sensors.left(ctx, &event.world, event.chunk);
        logged(ctx, done);
    }

    #[orewyn::on_world("orewyn:world/unloaded")]
    fn world_gone(&mut self, ctx: &mut Ctx, _event: &WorldEvent) {
        self.sensors.unloaded(ctx);
    }

    #[orewyn::on_world("orewyn:world/reset")]
    fn reset(&mut self, ctx: &mut Ctx, event: &WorldEvent) {
        let done = self.sensors.left(ctx, &event.world, None);
        logged(ctx, done);
    }
}
