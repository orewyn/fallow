//! A plugin that grows an oak and buries diamond ore under it, with the features of vanilla's
//! generator. It links `fallow:world-gen` as a library, and what `/place` writes into the
//! world from `fallow:commands`, without the plugin of either. It also asks for the tree of a
//! sapling, which the plugin that claims `grow-tree` of it grows.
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

    /// Grows the tree of the sapling, azalea or mushroom at once
    #[orewyn::command("sapling <pos:block_pos>", level = 2)]
    #[allow(clippy::unused_self, reason = "the SDK calls a command as a method")]
    fn sapling(&mut self, ctx: &mut Ctx, cmd: &Command, pos: BlockPos) -> Result<(), Error> {
        let world = ctx.world(cmd.world())?;
        ctx.grow_tree(world, pos)?;
        Ok(())
    }

    #[orewyn::grew]
    #[allow(clippy::unused_self, reason = "the SDK calls a handler as a method")]
    fn grew(&mut self, ctx: &mut Ctx, reply: &Answer<bool>) {
        let said = format!("grew: {:?}", reply.result);
        if let Err(e) = ctx.send_message_for_all(said) {
            ctx.warn(format!("could not tell what grew: {e}"));
        }
    }
}
