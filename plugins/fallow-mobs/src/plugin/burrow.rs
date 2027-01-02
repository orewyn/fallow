//! What `think` does with the world for the mobs that dig and lay eggs.

use fallow_mobs::Egg;
use orewyn::prelude::*;
use orewyn::world::host::types::handles::WorldHandle as Handle;
use orewyn::world::host::worlds::read;

/// The blocks that a sniffer digs in.
pub(super) const DIGGABLE: &str = "minecraft:sniffer_diggable_block";
/// The ticks before an egg can be picked up.
const DELAY: u32 = 10;

/// The handle of the prelude for the handle of the contract.
pub(super) fn world(ctx: &mut Ctx, handle: Handle) -> Result<WorldHandle, Error> {
    ctx.world(&read::id(handle)?)
}

/// The first of `places` that is of the tag `tag` and has air above it.
pub(super) fn diggable(
    ctx: &mut Ctx,
    at: WorldHandle,
    places: &[BlockPos],
    tag: &str,
) -> Option<BlockPos> {
    let both: Vec<BlockPos> = places
        .iter()
        .flat_map(|&at| [at, BlockPos { y: at.y + 1, ..at }])
        .collect();
    let blocks = ctx.blocks(at, &both).ok()?;
    let found = places
        .iter()
        .zip(blocks.as_chunks::<2>().0)
        .find(|(_, pair)| {
            let name = |state: Option<BlockState>| {
                let full = ctx.block_state_name(state?).ok()?;
                full.split('[').next().map(ToString::to_string)
            };
            let above = name(pair[1]);
            above.as_deref() == Some("minecraft:air")
                && name(pair[0]).is_some_and(|block| ctx.block_tagged(&block, tag) == Ok(true))
        });
    found.map(|(&place, _)| place)
}

/// Drops each egg where its parent stands.
pub(super) fn drop_eggs(ctx: &mut Ctx, at: WorldHandle, eggs: &[Egg]) -> Result<(), Error> {
    for egg in eggs {
        let Vec3 { x, y, z } = egg.at;
        ctx.spawn_item(
            at,
            [x, y + 0.5, z],
            [0.0, 0.2, 0.0],
            &Item::new(egg.item),
            DELAY,
        )?;
    }
    Ok(())
}
