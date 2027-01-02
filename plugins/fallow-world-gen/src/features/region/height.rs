//! Priming and updating of heightmaps.

use crate::math::java;
use alloc::vec::Vec;

use orewyn::chunks::Dimension;

use super::{ChunkData, Region, Shared, index};
use crate::features::heightmap::Heightmap;
use crate::features::registry::narrow::UNREAD;
use crate::features::registry::{Narrow, State};

/// For each of `maps`, the first Y above the top counting block.
pub(super) fn prime<const N: usize>(
    shared: &Shared,
    states: &[Narrow],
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
            let hit = shared.heights.mask(State::from(state)) & *pending;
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

/// The maps that follow writes.
pub(super) const FINAL: [Heightmap; 4] = [
    Heightmap::WorldSurface,
    Heightmap::OceanFloor,
    Heightmap::MotionBlocking,
    Heightmap::MotionBlockingNoLeaves,
];

/// Primes those of `maps` that the chunk does not have yet, all in one pass.
pub(super) fn prime_missing<const N: usize>(
    shared: &Shared,
    chunk: &mut ChunkData,
    extent: Dimension,
    maps: [Heightmap; N],
) {
    if maps
        .iter()
        .all(|map| chunk.heightmaps[map.index()].is_some())
    {
        return;
    }
    let primed = prime(shared, &chunk.states, extent, maps);
    for (map, heights) in maps.into_iter().zip(primed) {
        chunk.heightmaps[map.index()].get_or_insert(heights);
    }
}

/// Updates the maps that follow writes, after `state` was written at `at`, in the chunk.
/// Every status from `terrain` on keeps the final heightmaps and not the `_WG` ones
/// (those that the status keeps). A map that is not primed yet needs no update.
pub(super) fn update_final_heights(
    chunk: &mut ChunkData,
    shared: &Shared,
    extent: Dimension,
    [x, y, z]: [i32; 3],
    state: State,
) {
    for map in FINAL {
        if let Some(h) = chunk.heightmaps[map.index()].as_mut() {
            update_height(h, shared, &chunk.states, extent, map, x, y, z, state);
        }
    }
}

/// Updates the map for a changed block.
#[allow(clippy::too_many_arguments, reason = "mirrors Heightmap.update")]
fn update_height(
    heights: &mut [i16],
    shared: &Shared,
    states: &[Narrow],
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
                .opaque(map, State::from(states[index(min_y, x, below, z)]))
            {
                found = below + 1;
                break;
            }
        }
        heights[slot] = java::i2s(found - min_y);
    }
}

impl Region {
    /// [`Region::height`] of a lazy region, found by a look down the column. The `_WG` maps
    /// are those of the blocks before any write.
    // ponytail: no map is kept, so a column that is asked for again is looked through again.
    // Upgrade path: keep the heights of the columns asked for, and update them on writes.
    fn scanned_height(&self, map: Heightmap, x: i32, z: i32) -> i32 {
        let Some(chunk) = self.chunk((x >> 4, z >> 4)) else {
            return self.min_y();
        };
        let counts = |y: &i32| {
            let at = index(self.min_y(), x, *y, z);
            let before = chunk.lazy.as_ref().and_then(|l| l.written.get(&at));
            let state = match before {
                Some(&before) if WORLDGEN.contains(&map) && before != UNREAD => State::from(before),
                _ => self.get(x, *y, z),
            };
            self.shared.heights.opaque(map, state)
        };
        let top = (self.min_y()..=self.max_y()).rev().find(counts);
        top.map_or_else(|| self.min_y(), |y| y + 1)
    }

    /// The six maps of the chunk at `pos`, by [`Heightmap::index`], as a served chunk has
    /// them: heights above the lowest block, `z * 16 + x`. The `_WG` maps of a served chunk
    /// are those of its blocks after decoration, so they equal the final ones. The final maps
    /// that the region holds are used, and the others are primed in one pass. Only for a chunk
    /// that no [`Region::set_raw`] has written since a map of it was primed.
    pub(crate) fn served_heights(&mut self, pos: (i32, i32)) -> Option<[&[i16]; 6]> {
        let chunk = self.chunks.get_mut(pos)?;
        prime_missing(&self.shared, chunk, self.extent, FINAL);
        let [_, surface, _, floor, motion, no_leaves] =
            chunk.heightmaps.each_ref().map(Option::as_deref);
        Some([surface?, surface?, floor?, floor?, motion?, no_leaves?])
    }

    /// The Y of the first block above the highest that counts, as
    /// generation reads it (one more than the highest taken block).
    pub fn height(&mut self, map: Heightmap, x: i32, z: i32) -> i32 {
        if self.is_lazy() {
            return self.scanned_height(map, x, z);
        }
        let shared = &*self.shared;
        let extent = self.extent;
        let Some(chunk) = self.chunks.get_mut((x >> 4, z >> 4)) else {
            return extent.min_y;
        };
        // Asked millions of times: look no further than the map when it is there.
        if chunk.heightmaps[map.index()].is_none() {
            // The first question for a final map primes all four: the others follow soon.
            if FINAL.contains(&map) {
                prime_missing(shared, chunk, extent, FINAL);
            } else {
                prime_missing(shared, chunk, extent, WORLDGEN);
            }
        }
        let h = chunk.heightmaps[map.index()]
            .as_ref()
            .map_or(0, |h| h[java::index((z & 15) * 16 + (x & 15))]);
        i32::from(h) + extent.min_y
    }
}
