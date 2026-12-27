//! A plugin that takes the day and the weather of `fallow-daylight` and not the plugin
//! `fallow:daylight`: they run in the main world and in no other.
//! Turn `vanilla:daylight` off, else both run.
#![no_std]
#![forbid(unsafe_code)]

use fallow_daylight::Daylight;
use orewyn::prelude::*;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct MainWorldDay {
    day: Daylight,
}

#[orewyn::handlers]
impl MainWorldDay {
    #[orewyn::start]
    fn start(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        self.day.add("orewyn:world");
        ctx.every("day", 1)
    }

    #[orewyn::timer]
    fn tick(&mut self, ctx: &mut Ctx, _name: &str) {
        self.day.tick(ctx);
    }
}
