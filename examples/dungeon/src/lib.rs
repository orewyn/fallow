//! A plugin that takes the monster spawners and not the plugin `fallow:mobs`. It runs them as
//! vanilla does and counts their ticks, which `/dungeon` tells.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::format;

use fallow_mobs::spawners::Spawners;
use orewyn::blocks::Level;
use orewyn::prelude::*;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct Dungeon {
    spawners: Spawners,
    /// The ticks that its spawners got.
    ticks: u64,
}

#[orewyn::handlers]
impl Dungeon {
    #[orewyn::block_entity_tick]
    fn tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> Result<(), Error> {
        self.ticks += 1;
        self.spawners.tick(ctx, level, at)
    }

    #[orewyn::command("dungeon")]
    fn dungeon(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let Some(player) = cmd.sender else {
            return Ok(());
        };
        let ran = if self.ticks > 0 { "run" } else { "rest" };
        ctx.tell(player, format!("the spawners {ran}"))
    }
}
