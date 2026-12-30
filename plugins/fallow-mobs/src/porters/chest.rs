//! The chests near one that carries.

use orewyn::prelude::*;

/// The blocks to each side and up and down in which chests count.
const SIDE: i32 = 32;
const UP: i32 = 8;

/// What an errand goes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Want {
    /// A copper chest, to take from.
    Source,
    /// A chest or trapped chest, to put into.
    Store,
}

impl Want {
    fn is(self, name: &str) -> bool {
        match self {
            Self::Source => name.ends_with("copper_chest"),
            Self::Store => matches!(name, "minecraft:chest" | "minecraft:trapped_chest"),
        }
    }
}

/// Whether the block at `at` is still one that the errand wants.
pub(super) fn is_at(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
    want: Want,
) -> Result<bool, Error> {
    let Some(state) = ctx.block(world, at)? else {
        return Ok(false);
    };
    let name = ctx.block_state_name(state)?;
    Ok(want.is(name.split('[').next().unwrap_or(&name)))
}

/// The nearest chest of the wanted kind around `from` that is none of `seen`.
///
/// `ponytail:` a locked chest is passed by its NBT, and a chest under a block or a cat is not.
/// Upgrade path: what the instance says of a chest that cannot open.
pub(super) fn nearest(
    ctx: &mut Ctx,
    world: WorldHandle,
    from: BlockPos,
    want: Want,
    seen: &[BlockPos],
) -> Result<Option<BlockPos>, Error> {
    let span = |v: i32| (v - SIDE) >> 4..=(v + SIDE) >> 4;
    let chunks: Vec<ChunkPos> = span(from.x)
        .flat_map(|x| span(from.z).map(move |z| ChunkPos::from([x, z])))
        .collect();
    let mut found: Vec<BlockPos> = ctx
        .block_entities(world, &chunks)?
        .into_iter()
        .filter(|e| e.nbt.windows(5).any(|w| w == b"chest"))
        .filter(|e| !e.nbt.windows(4).any(|w| w == b"lock"))
        .map(|e| BlockPos::new(e.at.x, e.at.y, e.at.z))
        .filter(|at| {
            (at.x - from.x).abs() <= SIDE
                && (at.y - from.y).abs() <= UP
                && (at.z - from.z).abs() <= SIDE
                && !seen.contains(at)
        })
        .collect();
    found
        .sort_by_key(|at| (at.x - from.x).pow(2) + (at.y - from.y).pow(2) + (at.z - from.z).pow(2));
    for at in found {
        if is_at(ctx, world, at, want)? {
            return Ok(Some(at));
        }
    }
    Ok(None)
}
