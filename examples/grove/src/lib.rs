//! A plugin that grows an oak and buries diamond ore under it, with the features of vanilla's
//! generator. It links `fallow:world-gen` as a library, and what `/place` writes into the
//! world from `fallow:commands`, without the plugin of either.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use fallow_commands::{Placing, place};
use fallow_world_gen::contract::Generators;
use orewyn::prelude::*;

/// How far under the tree the ore goes.
const DEPTH: i32 = 8;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct Grove {
    /// Keeps the vanilla data that it read, for the next grove.
    generators: Generators,
}

#[orewyn::handlers]
impl Grove {
    /// Grows an oak with diamond ore under it
    #[orewyn::command("grove <pos:block_pos>", level = 2)]
    fn grove(&mut self, ctx: &mut Ctx, cmd: &Command, pos: BlockPos) -> Result<(), Error> {
        let [x, y, z]: [i32; 3] = pos.into();
        let features = [
            ([x, y, z], "minecraft:oak"),
            ([x, y - DEPTH, z], "minecraft:ore_diamond_large"),
        ];
        for (at, feature) in features {
            let what = Placing::Feature(feature);
            let said = place(ctx, &mut self.generators, cmd.world(), at, what)?;
            cmd.succeed(ctx, said);
        }
        Ok(())
    }
}
