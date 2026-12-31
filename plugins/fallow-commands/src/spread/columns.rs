//! Where an entity lands in a column, as vanilla finds it. A column of a chunk that is not
//! loaded is waited for: its chunk is kept loaded, which also generates it.

use alloc::collections::{BTreeMap, BTreeSet};

use orewyn::prelude::*;

/// Where `/spreadplayers` puts an entity of one column.
#[derive(Debug, Clone, Copy)]
pub(super) struct Landing {
    pub(super) y: i32,
    /// Whether the block below holds it: it blocks motion and is below the height limit.
    pub(super) safe: bool,
}

/// The heights of the world that the command runs in.
#[derive(Debug, Clone, Copy)]
pub(super) struct Heights {
    pub(super) min: i32,
    pub(super) max: i32,
}

/// The new columns that one tick reads at most. Each reads a whole height of blocks, so that
/// a wide area read at once passes the hang deadline.
const COLUMNS_A_TICK: u32 = 256;

/// The columns that are read, and the chunks that are kept loaded to read more.
#[derive(Debug, Default)]
pub(super) struct Columns {
    read: BTreeMap<[i32; 2], Landing>,
    kept: BTreeSet<[i32; 2]>,
    /// The new columns that this tick has tried to read.
    tried: u32,
}

impl Columns {
    /// Allows the reads of another tick.
    pub(super) const fn next_tick(&mut self) {
        self.tried = 0;
    }

    /// The landing of the column at `[x, z]`, `None` until its chunk is loaded and a tick has
    /// room to read it.
    pub(super) fn landing(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        heights: Heights,
        [x, z]: [i32; 2],
    ) -> Result<Option<Landing>, Error> {
        if let Some(&landing) = self.read.get(&[x, z]) {
            return Ok(Some(landing));
        }
        if self.tried >= COLUMNS_A_TICK {
            return Ok(None);
        }
        self.tried += 1;
        let column = BlockPos::new(x, 0, z);
        let Some(top) = ctx.height(world, HeightKind::WorldSurface, column)? else {
            // A plugin holds only so many chunks. The rest wait until these are read.
            let chunk = [x >> 4, z >> 4];
            if ctx.keep_chunk(world, chunk).is_ok() {
                self.kept.insert(chunk);
            }
            return Ok(None);
        };
        let Some(landing) = land(ctx, world, heights, column, top)? else {
            return Ok(None);
        };
        self.read.insert([x, z], landing);
        Ok(Some(landing))
    }

    /// Lets go of the chunks that were kept.
    pub(super) fn release(&mut self, ctx: &mut Ctx, world: WorldHandle) -> Result<(), Error> {
        for chunk in core::mem::take(&mut self.kept) {
            ctx.release_chunk(world, chunk)?;
        }
        Ok(())
    }
}

/// Vanilla looks down from the height limit for the first block with two of air above it.
/// `top` is the first y above every block of the column, so the look starts there.
fn land(
    ctx: &mut Ctx,
    world: WorldHandle,
    heights: Heights,
    BlockPos { x, z, .. }: BlockPos,
    top: i32,
) -> Result<Option<Landing>, Error> {
    let air = [
        ctx.block_state("minecraft:air")?,
        ctx.block_state("minecraft:cave_air")?,
        ctx.block_state("minecraft:void_air")?,
    ];
    let start = heights.max.min(top.saturating_add(1));
    // Whether the two blocks above the next one are air.
    let mut above = [false; 2];
    let mut y = start.saturating_add(1);
    while y >= heights.min {
        let state = if y >= top {
            air[0]
        } else {
            match ctx.block(world, [x, y, z])? {
                Some(state) => state,
                None => return Ok(None),
            }
        };
        let empty = air.contains(&state);
        if y < start && !empty && above == [true; 2] {
            let name = ctx.block_state_name(state)?;
            let block = name.split('[').next().unwrap_or(&name);
            let safe =
                y < heights.max && ctx.block_tagged(block, "minecraft:entities_can_teleport_to")?;
            return Ok(Some(Landing { y: y + 1, safe }));
        }
        above = [empty, above[0]];
        y -= 1;
    }
    Ok(Some(Landing {
        y: heights.max.saturating_add(1),
        safe: false,
    }))
}
