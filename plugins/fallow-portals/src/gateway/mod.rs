//! End gateways that lead nowhere yet. Vanilla finds the exit at once; a plugin keeps the
//! chunks that the search reads loaded and looks again each tick, while the traveller waits.

mod search;

use alloc::collections::BTreeMap;

use fallow_end::GatewayBlock;
use orewyn::prelude::*;

use crate::rules::Portals;
use search::{Cell, Chunk, Chunks, Exit, HEIGHT, Missing};

const END: &str = "minecraft:the_end";
/// How long Orewyn lets a traveller wait; a search that takes longer is given up.
const GIVE_UP: u32 = 1200;
/// The most chunks that one search copies in a tick.
const CHUNKS_A_TICK: u32 = 2;

/// The search for the exit of one gateway.
// ponytail: forgotten on a reload, so a traveller that waits then stays; the next entry after
// its wait searches again. Upgrade path: the save and restore hooks.
pub(crate) struct Search {
    world: String,
    gateway: BlockPos,
    chunks: Chunks,
    kept: Vec<[i32; 2]>,
    ticks: u32,
}

impl Portals {
    /// Something waits at an end gateway with no exit. In the End, a search for one begins,
    /// which [`Portals::seek_exits`] runs. Vanilla leaves the gateways of other worlds shut.
    ///
    /// # Errors
    ///
    /// When the world is gone.
    pub fn gateway_entered(
        &mut self,
        ctx: &mut Ctx,
        world: &str,
        gateway: BlockPos,
    ) -> Result<bool, Error> {
        let handle = ctx.world(world)?;
        if ctx.dimension(handle)? != END {
            return Ok(false);
        }
        let known = |s: &Search| s.world == world && s.gateway == gateway;
        if !self.searches.iter().any(known) {
            self.searches.push(Search {
                world: world.into(),
                gateway,
                chunks: Chunks::new(),
                kept: Vec::new(),
                ticks: 0,
            });
        }
        Ok(true)
    }

    /// Runs the open searches for one tick. Returns whether one is still open.
    pub fn seek_exits(&mut self, ctx: &mut Ctx) -> bool {
        let searches = core::mem::take(&mut self.searches);
        for mut search in searches {
            match seek(ctx, &mut search) {
                Ok(false) if search.ticks < GIVE_UP => {
                    self.searches.push(search);
                    continue;
                }
                Ok(false) => ctx.warn("gave up the search for the exit of an end gateway"),
                Ok(true) => {}
                Err(e) => ctx.warn(format!("could not find the exit of an end gateway: {e}")),
            }
            release(ctx, &search);
        }
        !self.searches.is_empty()
    }
}

/// Returns whether the gateway has its exit.
fn seek(ctx: &mut Ctx, search: &mut Search) -> Result<bool, Error> {
    search.ticks += 1;
    let world = ctx.world(&search.world)?;
    for _ in 0..CHUNKS_A_TICK {
        let at = <[i32; 3]>::from(search.gateway);
        let Missing(chunk) = match search::search(&search.chunks, at) {
            Ok(exit) => return build(ctx, world, search.gateway, &exit).map(|()| true),
            Err(missing) => missing,
        };
        // Also for a chunk that this search holds: another search may have let it go.
        // ponytail: a plugin holds at most 256 chunks, about six searches at once. A
        // further one waits for room; let go of chunks that are copied to raise it.
        if ctx.keep_chunk(world, chunk).is_err() {
            break;
        }
        if !search.kept.contains(&chunk) {
            search.kept.push(chunk);
        }
        let Some(copy) = copy(ctx, world, chunk)? else {
            break;
        };
        search.chunks.insert(chunk, copy);
    }
    Ok(false)
}

/// The blocks of a chunk, or `None` while it is not loaded.
fn copy(ctx: &mut Ctx, world: WorldHandle, [cx, cz]: [i32; 2]) -> Result<Option<Chunk>, Error> {
    let air = ctx.block_state("minecraft:air")?;
    let end_stone = ctx.block_state("minecraft:end_stone")?;
    let mut full: BTreeMap<BlockState, bool> = BTreeMap::new();
    let mut chunk = Chunk::new();
    for z in cz * 16..cz * 16 + 16 {
        for x in cx * 16..cx * 16 + 16 {
            // Above the highest block that is not air there is nothing to copy.
            let column = BlockPos::new(x, 0, z);
            let Some(end) = ctx.height(world, HeightKind::WorldSurface, column)? else {
                return Ok(None);
            };
            for y in 0..end.min(HEIGHT) {
                let Some(state) = ctx.block(world, [x, y, z])? else {
                    return Ok(None);
                };
                if state == air {
                    continue;
                }
                let full = if let Some(&full) = full.get(&state) {
                    full
                } else {
                    let is = ctx.block_properties(state)?.full_cube;
                    full.insert(state, is);
                    is
                };
                let cell = Cell {
                    air: false,
                    full,
                    end_stone: state == end_stone,
                };
                chunk.set([x, y, z], cell);
            }
        }
    }
    Ok(Some(chunk))
}

/// Makes the island and the gateway back, and gives both gateways their exit.
fn build(ctx: &mut Ctx, world: WorldHandle, from: BlockPos, exit: &Exit) -> Result<(), Error> {
    let air = ctx.block_state("minecraft:air")?;
    let bedrock = ctx.block_state("minecraft:bedrock")?;
    let gateway = ctx.block_state("minecraft:end_gateway")?;
    let stone = ctx.block_state("minecraft:end_stone")?;
    let [x, y, z] = exit.gateway;
    let mut blocks: Vec<(BlockPos, BlockState)> =
        exit.island.iter().map(|&at| (at.into(), stone)).collect();
    blocks.extend(fallow_end::gateway().map(|([dx, dy, dz], block)| {
        let state = match block {
            GatewayBlock::Gateway => gateway,
            GatewayBlock::Bedrock => bedrock,
            GatewayBlock::Air => air,
        };
        (BlockPos::new(x + dx, y + dy, z + dz), state)
    }));
    ctx.set_blocks(world, &blocks, false)?;
    // The way back first, and last the way out, which sends the traveller on.
    ctx.set_gateway_exit(world, exit.gateway, from, false)?;
    ctx.set_gateway_exit(world, from, exit.gateway, false)
}

fn release(ctx: &mut Ctx, search: &Search) {
    let Ok(world) = ctx.world(&search.world) else {
        return;
    };
    for &chunk in &search.kept {
        if let Err(e) = ctx.release_chunk(world, chunk) {
            ctx.warn(format!("could not release a chunk: {e}"));
        }
    }
}
