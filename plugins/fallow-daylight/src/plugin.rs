//! The plugin `fallow:daylight`, which this package and `plugins/fallow` compile.

use orewyn::blocks::{ItemCost, Level};
use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:daylight")]
#[derive(Default)]
pub(crate) struct Daylight {
    rules: fallow_daylight::Daylight,
    sleep: fallow_daylight::Sleep,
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

    #[orewyn::on_world("orewyn:world/player-entered")]
    fn entered(&mut self, _ctx: &mut Ctx, event: &WorldEvent) {
        self.sleep.entered(event.player, &event.world);
    }

    #[orewyn::on_world("orewyn:world/player-left")]
    fn left(&mut self, _ctx: &mut Ctx, event: &WorldEvent) {
        // A player that goes to another world of this instance stays.
        if event.other_world.is_empty() {
            self.sleep.left(event.player);
        }
    }

    #[orewyn::use_block]
    fn rest(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        used: orewyn::blocks::BlockUse,
        item: &str,
    ) -> Option<ItemCost> {
        let took = {
            let player = used.player;
            // Only on request, as the day: else Orewyn's beds answer the click.
            ctx.setting_as("sleep") == Some(true)
                && self.sleep.use_block(ctx, level, at, player, item)
        };
        took.then_some(ItemCost::Keep)
    }

    #[orewyn::dispensed]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn charge(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        _facing: u8,
        item: &str,
    ) -> Option<ItemCost> {
        // Only with the plugin's beds and anchors: else Orewyn's own rule runs.
        if ctx.setting_as("sleep") != Some(true) {
            return None;
        }
        fallow_daylight::Sleep::dispensed(ctx, level, at, item)
    }

    #[orewyn::timer]
    fn day(&mut self, ctx: &mut Ctx, _name: &str) {
        // Only on request: Orewyn's own day runs unless `vanilla:daylight` is off, and both
        // at once would run it twice.
        if ctx.setting_as("run") == Some(true) {
            self.rules.tick(ctx);
        }
        // After the day, so that the morning of a skipped night holds.
        if ctx.setting_as("sleep") == Some(true) {
            self.sleep.tick(ctx);
        }
    }
}
