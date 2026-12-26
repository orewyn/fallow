//! `Heightmap.primeHeightmaps` and `Heightmap.update`.

use crate::math::java;
use alloc::vec::Vec;

use orewyn::chunks::Dimension;

use super::{ChunkData, Region, Shared, index};
use crate::features::heightmap::Heightmap;
use crate::features::registry::State;

/// `Heightmap.primeHeightmaps`: for each of `maps`, the first Y above the top counting block.
pub(super) fn prime<const N: usize>(
    shared: &Shared,
    states: &[State],
    extent: Dimension,
    maps: [Heightmap; N],
) -> [Vec<i16>; N] {
    let mut out = maps.map(|_| vec![0i16; 256]);
    // The maps that each column still lacks, and the columns that lack any.
    let mut pending = [maps.iter().fold(0, |bits, map| bits | map.bit()); 256];
    let mut open = 256;
    let empty_is_zero = shared.heights.mask(0) == 0;
    // One pass down the layers, in the order of memory, for all maps at once.
    let layers = states
        .as_chunks::<256>()
        .0
        .iter()
        .take(java::index(extent.height));
    for (level, layer) in layers.enumerate().rev() {
        // Most layers are the air above the terrain: state 0, which counts for nothing.
        if empty_is_zero && layer.iter().fold(0, |any, &s| any | s) == 0 {
            continue;
        }
        let top = java::i2s(java::count(level + 1));
        for (slot, (&state, pending)) in layer.iter().zip(&mut pending).enumerate() {
            let hit = shared.heights.mask(state) & *pending;
            if hit == 0 {
                continue;
            }
            for (map, heights) in maps.iter().zip(&mut out) {
                if hit & map.bit() != 0 {
                    heights[slot] = top;
                }
            }
            *pending &= !hit;
            open -= usize::from(*pending == 0);
        }
        if open == 0 {
            break;
        }
    }
    out
}

/// The maps that are taken from the terrain and that no later write changes.
pub(super) const WORLDGEN: [Heightmap; 2] = [Heightmap::WorldSurfaceWg, Heightmap::OceanFloorWg];

/// Primes the two `_WG` maps of a chunk that does not have them yet.
pub(super) fn prime_worldgen(shared: &Shared, chunk: &mut ChunkData, extent: Dimension) {
    let maps = WORLDGEN;
    if maps
        .iter()
        .all(|map| chunk.heightmaps[map.index()].is_some())
    {
        return;
    }
    let primed = prime(shared, &chunk.states, extent, maps);
    for (map, heights) in maps.into_iter().zip(primed) {
        chunk.heightmaps[map.index()] = Some(heights);
    }
}

/// Updates the maps that follow writes, after `state` was written at `at`, in the chunk.
/// Every status from `terrain` on keeps the final heightmaps and not the `_WG` ones
/// (`ChunkStatus.heightmapsAfter`). A map that is not primed yet needs no update.
pub(super) fn update_final_heights(
    chunk: &mut ChunkData,
    shared: &Shared,
    extent: Dimension,
    [x, y, z]: [i32; 3],
    state: State,
) {
    for map in [
        Heightmap::WorldSurface,
        Heightmap::OceanFloor,
        Heightmap::MotionBlocking,
        Heightmap::MotionBlockingNoLeaves,
    ] {
        if let Some(h) = chunk.heightmaps[map.index()].as_mut() {
            update_height(h, shared, &chunk.states, extent, map, x, y, z, state);
        }
    }
}

/// `Heightmap.update`.
#[allow(clippy::too_many_arguments, reason = "mirrors Heightmap.update")]
fn update_height(
    heights: &mut [i16],
    shared: &Shared,
    states: &[State],
    extent: Dimension,
    map: Heightmap,
    x: i32,
    y: i32,
    z: i32,
    state: State,
) {
    let min_y = extent.min_y;
    let slot = java::index(z * 16 + x);
    let first_available = i32::from(heights[slot]) + min_y;
    if y <= first_available - 2 {
        return;
    }
    if shared.heights.opaque(map, state) {
        if y >= first_available {
            heights[slot] = java::i2s(y + 1 - min_y);
        }
    } else if first_available - 1 == y {
        let mut found = min_y;
        for below in (min_y..y).rev() {
            if shared
                .heights
                .opaque(map, states[index(min_y, x, below, z)])
            {
                found = below + 1;
                break;
            }
        }
        heights[slot] = java::i2s(found - min_y);
    }
}

impl Region {
    /// `getHeight(type, x, z)`: the Y of the first block above the highest that counts, as
    /// `WorldGenRegion.getHeight` returns it (one more than the highest taken block).
    pub fn height(&mut self, map: Heightmap, x: i32, z: i32) -> i32 {
        let shared = &*self.shared;
        let extent = self.extent;
        let Some(chunk) = self.chunks.get_mut((x >> 4, z >> 4)) else {
            return extent.min_y;
        };
        if chunk.heightmaps[map.index()].is_none() {
            let [heights] = prime(shared, &chunk.states, extent, [map]);
            chunk.heightmaps[map.index()] = Some(heights);
        }
        let h = chunk.heightmaps[map.index()]
            .as_ref()
            .map_or(0, |h| h[java::index((z & 15) * 16 + (x & 15))]);
        i32::from(h) + extent.min_y
    }
}
