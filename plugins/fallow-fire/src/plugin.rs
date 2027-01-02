//! The plugin `fallow:fire`, which this package and `plugins/fallow` compile.

use orewyn::blocks::{Level, Strike, StrikeOutcome};
use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:fire")]
#[derive(Default)]
pub(crate) struct Fire {
    rules: fallow_fire::Fire,
}

#[orewyn::handlers(id = "fallow:fire")]
impl Fire {
    #[orewyn::struck]
    #[allow(clippy::unused_self, reason = "a handler is a method of the plugin")]
    fn hit(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        strike: &Strike,
    ) -> StrikeOutcome {
        fallow_fire::struck(ctx, level, at, strike)
    }

    #[orewyn::doused]
    #[allow(clippy::unused_self, reason = "a handler is a method of the plugin")]
    fn melt(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        _who: &HitTarget,
        may_interact: bool,
    ) {
        fallow_fire::doused(ctx, level, at, may_interact);
    }

    #[orewyn::tick]
    fn watch(&mut self, ctx: &mut Ctx) {
        self.rules.watch(ctx);
    }

    #[orewyn::scheduled_tick]
    fn burn(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.rules.scheduled_tick(ctx, level, at);
    }

    #[orewyn::random_tick]
    fn light(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.rules.random_tick(ctx, level, at);
    }
}
