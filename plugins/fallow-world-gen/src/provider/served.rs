//! A served chunk's blocks and heightmaps, taken from the region that holds it.

use alloc::string::String;

use orewyn::chunks::Chunk;

use super::convert::{self, MAPS};
use crate::features::{ChunkData, FeatureWorld};

/// Takes the blocks of `chunk` from `data`, a chunk section at a time.
pub(super) fn region_blocks(
    chunk: &mut Chunk,
    heights: core::ops::RangeInclusive<i32>,
    air: u32,
    world: &FeatureWorld,
    data: &ChunkData,
) -> Result<(), String> {
    let min_y = world.region().min_y();
    let (x0, z0) = (chunk.pos.x * 16, chunk.pos.z * 16);
    // Feature states are the block state IDs of the vanilla report.
    convert::sections_into(chunk, heights, air, |y0, ids| {
        let section = usize::try_from(y0 - min_y)
            .ok()
            .and_then(|above| data.states().get(above * 256..above * 256 + ids.len()));
        match section {
            Some(states) => {
                for (id, state) in ids.iter_mut().zip(states) {
                    *id = u32::from(*state);
                }
            }
            // Outside the height of the region: every block of it is the same.
            None => ids.fill(world.state(x0, y0, z0)),
        }
        Ok(())
    })
}

/// Writes the heightmaps of the chunk at `pos` into `chunk`.
pub(super) fn served_heightmaps(
    chunk: &mut Chunk,
    world: &mut FeatureWorld,
    pos: (i32, i32),
) -> Option<()> {
    let maps = world.region_mut().served_heights(pos)?;
    for (kind, map) in MAPS {
        let mut out = [0_u16; 256];
        for (to, from) in out.iter_mut().zip(maps[map.index()]) {
            *to = u16::try_from(*from).unwrap_or(0);
        }
        chunk.heightmaps.set_map(kind, out);
    }
    Some(())
}
