//! The plugin `fallow:daylight`, which this package and `plugins/fallow` compile.

use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:daylight")]
#[derive(Default)]
pub(crate) struct Daylight {
    rules: fallow_daylight::Daylight,
}

#[orewyn::handlers(id = "fallow:daylight")]
impl Daylight {
    #[orewyn::start]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn start(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        ctx.every("day", 1)
    }

    #[orewyn::on_world("orewyn:world/loaded")]
    fn loaded(&mut self, _ctx: &mut Ctx, event: &WorldEvent) {
        self.rules.add(&event.world);
    }

    #[orewyn::on_world("orewyn:world/unloaded")]
    fn unloaded(&mut self, _ctx: &mut Ctx, event: &WorldEvent) {
        self.rules.remove(&event.world);
    }

    #[orewyn::timer]
    fn day(&mut self, ctx: &mut Ctx, _name: &str) {
        // Only on request: orewyn's own day runs unless `vanilla:daylight` is off, and both
        // at once would run it twice.
        if ctx.setting_as("run") == Some(true) {
            self.rules.tick(ctx);
        }
    }
}
