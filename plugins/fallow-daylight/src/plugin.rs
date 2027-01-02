//! The plugin `fallow:daylight`, which this package and `plugins/fallow` compile.

use orewyn::blocks::{Dispense, ItemCost, Level};
use orewyn::prelude::*;

/// Whether the config leaves `key` on, which it is unless it says `false`.
fn on(ctx: &Ctx, key: &str) -> bool {
    ctx.setting_as(key) != Some(false)
}

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:daylight")]
#[derive(Default)]
pub(crate) struct Daylight {
    rules: fallow_daylight::Daylight,
    sleep: fallow_daylight::Sleep,
    /// The tick that the day and the weather have run to.
    ran: Option<u64>,
}

/// How often the clock wakes the plugin while nobody is online, in ticks.
const CLOCK_EVERY: u32 = 100;

#[orewyn::handlers(id = "fallow:daylight")]
impl Daylight {
    #[orewyn::start]
    fn start(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        self.ran = Some(ctx.tick());
        ctx.every("clock", CLOCK_EVERY)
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
        let player = used.player;
        let taken = on(ctx, "sleep") && self.sleep.use_block(ctx, level, at, player, item);
        taken.then_some(ItemCost::Keep)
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
    ) -> Option<Dispense> {
        // Only with the plugin's beds and anchors: else the dispenser goes on as for any block.
        if !on(ctx, "sleep") {
            return None;
        }
        fallow_daylight::Sleep::dispensed(ctx, level, at, item)
    }

    /// Wakes the plugin while nobody is online: the tick that comes with it catches up.
    #[orewyn::timer]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn clock(&mut self, _ctx: &mut Ctx, _name: &str) {}

    #[orewyn::tick]
    fn day(&mut self, ctx: &mut Ctx) {
        let now = ctx.tick();
        // A plugin that fell behind further than one sleep drops the rest, as timers do.
        let slept = self.ran.map_or(1, |ran| now.saturating_sub(ran));
        let ticks = slept.min(u64::from(CLOCK_EVERY));
        self.ran = Some(now);
        // A config can switch it off, so that another plugin runs a day of its own.
        if on(ctx, "run") {
            self.rules.catch_up(ctx, ticks);
        }
        // After the day, so that the morning of a skipped night holds.
        if on(ctx, "sleep") {
            self.sleep.tick(ctx);
        }
    }
}
