//! What the hives ask of the instance, and tell it.

use fallow_nearby::feet;
use orewyn::blocks::BlockEntity;
use orewyn::nbt::{self, Tag};
use orewyn::prelude::*;

/// The world and the chunk of each player.
pub(super) fn players(ctx: &mut Ctx) -> Result<Vec<(WorldHandle, [i32; 2])>, Error> {
    let mut all = Vec::new();
    for player in ctx.online_players()? {
        if let Some(at) = feet(ctx, player) {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "a position of a world fits"
            )]
            let chunk = [at.x, at.z].map(|v| (libm::floor(v) as i32) >> 4);
            all.push((ctx.world_of(player)?, chunk));
        }
    }
    Ok(all)
}

pub(super) fn state_name(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: [i32; 3],
) -> Result<Option<String>, Error> {
    match ctx.block(world, at)? {
        Some(state) => ctx.block_state_name(state).map(Some),
        None => Ok(None),
    }
}

/// Whether no bee can come out at `at`: it is not loaded or a full block.
pub(super) fn blocked(ctx: &mut Ctx, world: WorldHandle, at: [i32; 3]) -> Result<bool, Error> {
    match ctx.block(world, at)? {
        Some(state) => Ok(ctx.block_properties(state)?.full_cube),
        None => Ok(true),
    }
}

pub(super) fn write(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: [i32; 3],
    entity: &Tag,
) -> Result<(), Error> {
    let mut bytes = Vec::from([10]);
    nbt::write_payload(entity, &mut bytes);
    let block = BlockEntity {
        at: at.into(),
        nbt: bytes,
    };
    ctx.set_block_entities(world, &[block])
}
