//! A plugin that puts down a structure block in save mode. A redstone signal then saves the
//! block above it, which `/place template` of `fallow:commands` can place.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::vec;

use orewyn::blocks::BlockEntity;
use orewyn::chunks::tag::binary;
use orewyn::chunks::{Compound, Tag};
use orewyn::prelude::*;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct Saving;

#[orewyn::handlers]
#[expect(clippy::unused_self, reason = "a handler is a method of its plugin")]
impl Saving {
    /// Puts down a structure block that saves the block above it
    #[orewyn::command("savingblock <name:word> <pos:block_pos>", level = 2)]
    fn saving_block(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        name: &str,
        pos: BlockPos,
    ) -> Result<(), Error> {
        let world = ctx.world(cmd.world())?;
        let state = ctx.block_state("minecraft:structure_block[mode=save]")?;
        let at: [i32; 3] = pos.into();
        let entity = BlockEntity {
            at: at.into(),
            nbt: binary::write(&settings(name)),
        };
        ctx.build(world, vec![(at, state)], vec![entity], true)?;
        cmd.succeed(ctx, "Put down the structure block");
        Ok(())
    }
}

/// The block entity of a block that saves the one block above it as `name`.
fn settings(name: &str) -> Compound {
    let text = |value: &str| Tag::String(value.into());
    let mut data = Compound::default();
    data.insert("id".into(), text("minecraft:structure_block"));
    data.insert("name".into(), text(name));
    data.insert("mode".into(), text("SAVE"));
    for (key, value) in [("posY", 1), ("sizeX", 1), ("sizeY", 1), ("sizeZ", 1)] {
        data.insert(key.into(), Tag::Int(value));
    }
    for key in ["posX", "posZ"] {
        data.insert(key.into(), Tag::Int(0));
    }
    data
}
