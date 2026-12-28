//! A plugin that takes the rules of hives and not the plugin `fallow:mobs`.
//! `/hive <x> <y> <z>` tells the honey of the hive there, its bees and whether they stay in now.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::format;

use fallow_mobs::hives::{Hive, bees, stays_in};
use orewyn::nbt;
use orewyn::prelude::*;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct Apiary {
    /// The hives that players asked about.
    asked: u64,
}

#[orewyn::handlers]
impl Apiary {
    #[orewyn::command("hive <x:int> <y:int> <z:int>")]
    fn hive(&mut self, ctx: &mut Ctx, cmd: &Command, x: i32, y: i32, z: i32) -> Result<(), Error> {
        let Some(player) = cmd.sender else {
            return Ok(());
        };
        self.asked += 1;
        let world = ctx.world_of(player)?;
        let at = BlockPos::new(x, y, z);
        let state = match ctx.block(world, at)? {
            Some(state) => ctx.block_state_name(state)?,
            None => return ctx.tell(player, "no hive"),
        };
        let Some(hive) = Hive::parse(&state) else {
            return ctx.tell(player, "no hive");
        };
        let inside = ctx
            .block_entities(world, &[[x >> 4, z >> 4]])?
            .into_iter()
            .find(|e| e.at == at)
            .and_then(|e| nbt::read_unnamed(&e.nbt).ok())
            .map_or(0, |e| bees(&e).len());
        let raining = ctx.weather(world)? != Weather::Clear;
        let stay = if stays_in(ctx.world_time(world)?, raining) {
            "they stay in"
        } else {
            "they can come out"
        };
        ctx.tell(
            player,
            &format!(
                "hive {}: honey {}, bees {inside}, {stay}",
                self.asked, hive.honey
            ),
        )
    }
}
