//! Filling the containers of a world.

use orewyn::blocks::BlockEntity;
use orewyn::prelude::*;
use orewyn::random::hash_name;

use crate::container::{Unfilled, slots, twin};

/// Fills the container at `at`, and the other half of a double chest, from the
/// loot table that its block entity still names. Returns whether there was one:
/// `false` for a block without a table, such as a chest that was filled before,
/// and for a chunk that is not loaded.
///
/// The items are those of the table and the loot seed. The block changes at the
/// end of the tick, so a read in the same tick still sees the table.
///
/// # Errors
///
/// When the world handle is stale, a permission is missing or there is no such
/// table. The container keeps its table then, so no loot is lost.
pub fn fill_chest(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: impl Into<BlockPos>,
) -> Result<bool, Error> {
    let at = at.into();
    let Some(state) = ctx.block(world, at)? else {
        return Ok(false);
    };
    let state = ctx.block_state_name(state)?;
    let block = state.split('[').next().unwrap_or_default();
    let Some(size) = slots(block) else {
        return Ok(false);
    };
    let mut filled = fill_block(ctx, world, at, size)?;
    if let Some(step) = twin(&state) {
        let other = BlockPos::new(at.x + step[0], at.y + step[1], at.z + step[2]);
        let same = match ctx.block(world, other)? {
            Some(s) => ctx.block_state_name(s)?.split('[').next() == Some(block),
            None => false,
        };
        if same {
            filled |= fill_block(ctx, world, other, size)?;
        }
    }
    Ok(filled)
}

fn fill_block(ctx: &mut Ctx, world: WorldHandle, at: BlockPos, size: u8) -> Result<bool, Error> {
    let chunk = [at.x >> 4, at.z >> 4];
    let entities = ctx.block_entities(world, &[chunk])?;
    let Some(unfilled) = entities
        .iter()
        .find(|e| e.at == at)
        .and_then(|e| Unfilled::read(&e.nbt))
    else {
        return Ok(false);
    };
    let seed = unfilled.seed;
    let position: Vec<u8> = [at.x, at.y, at.z]
        .into_iter()
        .flat_map(i32::to_le_bytes)
        .collect();
    let position = hash_name(&unfilled.table) ^ hash_bytes(&position);
    // Vanilla draws a container with no seed from the random sequence of its
    // world, which the SDK does not give: the table and the place seed it.
    let seed = if seed == 0 {
        i64::from_le_bytes(position.to_le_bytes())
    } else {
        seed
    };
    let stacks = ctx.roll_loot(&unfilled.table, seed)?;
    let mut random = Random::seeded(u64::from_le_bytes(seed.to_le_bytes()), position, 0);
    let nbt = unfilled.filled(stacks, size, &mut random);
    // One write of the items and without the table, so neither is left behind.
    ctx.set_block_entities(world, &[BlockEntity { at, nbt }])?;
    Ok(true)
}

/// FNV-1a over bytes, as [`hash_name`] does over a name.
fn hash_bytes(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xCBF2_9CE4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01B3)
    })
}
