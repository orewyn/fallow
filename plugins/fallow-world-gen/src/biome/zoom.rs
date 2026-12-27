//! The biome of every block of a chunk: the chunk's biome resolver, which
//! picks, for each block, the nearest of the eight surrounding noise biomes after jittering
//! each by a hash of the world seed (a fuzzy zoom).

use alloc::vec::Vec;
mod fill;
#[cfg(test)]
mod fill_tests;
mod jitter;
mod wire;

use self::jitter::Jitters;

use crate::math::java;
use alloc::sync::Arc;

use sha2::{Digest, Sha256};

/// The first eight bytes, little endian, of the SHA-256 of
/// the seed as a little endian long (the hash of a long).
#[must_use]
pub fn obfuscate_seed(seed: i64) -> i64 {
    let digest = Sha256::digest(seed.to_le_bytes());
    let mut first = [0_u8; 8];
    first.copy_from_slice(&digest[..8]);
    i64::from_le_bytes(first)
}

/// For each quart of `noise`, whether it and the seven quarts after it, one step along
/// each axis, have the same biome. `false` for the last quart of an axis.
fn uniform_cells(noise: &[u16], y_size: usize) -> Vec<bool> {
    let (step_x, step_z) = (6 * y_size, y_size);
    // One axis at a time: a pair along Y, then two pairs along Z, then two squares along X.
    // Each pass reads only itself and later quarts, so it can write in place.
    let mut uniform: Vec<bool> = (0..noise.len())
        .map(|i| i % y_size + 1 < y_size && noise[i] == noise[i + 1])
        .collect();
    for i in 0..noise.len() {
        uniform[i] = i / step_z % 6 < 5
            && uniform[i]
            && uniform[i + step_z]
            && noise[i] == noise[i + step_z];
    }
    for i in 0..noise.len() {
        uniform[i] =
            i / step_x < 5 && uniform[i] && uniform[i + step_x] && noise[i] == noise[i + step_x];
    }
    uniform
}

/// The place of `name` in `seen`, added when it is new. The names of one generator are
/// shared, so the text is compared only where no pointer matches.
fn place_of(seen: &mut Vec<Arc<str>>, name: &Arc<str>) -> usize {
    let found = (seen.iter().position(|s| Arc::ptr_eq(s, name)))
        .or_else(|| seen.iter().position(|s| **s == **name));
    found.unwrap_or_else(|| {
        seen.push(Arc::clone(name));
        seen.len() - 1
    })
}

/// Appends to `seen` the biomes that it does not have yet. The names of one generator are
/// shared, so the text is compared only where no pointer matches.
pub(crate) fn add_distinct(seen: &mut Vec<Arc<str>>, biomes: &[Arc<str>]) {
    for b in biomes {
        place_of(seen, b);
    }
}

/// The noise biomes around a chunk (a margin of one quart on each side) and their jitters.
pub struct ChunkBiomes {
    min_quart: [i32; 3],
    y_size: usize,
    /// The biome of each quart, as its place in `distinct`.
    noise: Vec<u16>,
    /// The biomes of the quarts, each once, in order of first appearance.
    distinct: Vec<Arc<str>>,
    jitters: Jitters,
    /// For each parent quart, whether the eight around a block there have one biome.
    uniform: Vec<bool>,
    zoom_seed: i64,
    min_y: i32,
    max_y: i32,
}

impl ChunkBiomes {
    /// The distinct noise biomes that any block of this chunk can take (the eight neighbours of
    /// each block are drawn from these), in order of first appearance.
    #[must_use]
    pub fn distinct(&self) -> Vec<Arc<str>> {
        self.distinct.clone()
    }

    /// [`Self::distinct`] in place, which [`Self::fill_section`] takes a value for each of.
    #[must_use]
    pub fn distinct_biomes(&self) -> &[Arc<str>] {
        &self.distinct
    }

    /// Builds the table of chunk `(cx, cz)` of `height` blocks from `min_y`. `noise_biome`
    /// answers a quart position; `zoom_seed` is [`obfuscate_seed`] of the world seed.
    pub fn new(
        (cx, cz): (i32, i32),
        (min_y, height): (i32, i32),
        zoom_seed: i64,
        mut noise_biome: impl FnMut(i32, i32, i32) -> Arc<str>,
    ) -> Self {
        let min_quart = [cx * 4 - 1, (min_y >> 2) - 1, cz * 4 - 1];
        let y_size = java::index(height / 16 * 4 + 2);
        let mut noise = Vec::with_capacity(6 * y_size * 6);
        let mut distinct = Vec::new();
        let mut last: Option<(Arc<str>, u16)> = None;
        for x in 0..6 {
            for z in 0..6 {
                for y in 0..java::count(y_size) {
                    let (qx, qy, qz) = (min_quart[0] + x, min_quart[1] + y, min_quart[2] + z);
                    let name = noise_biome(qx, qy, qz);
                    // Biomes come in long runs: try the last one first.
                    let at = match &last {
                        Some((held, at)) if Arc::ptr_eq(held, &name) => *at,
                        _ => {
                            let at = place_of(&mut distinct, &name);
                            let at = u16::try_from(at).unwrap_or_default();
                            last = Some((name, at));
                            at
                        }
                    };
                    noise.push(at);
                }
            }
        }
        Self::of(
            min_quart,
            y_size,
            (noise, distinct),
            zoom_seed,
            (min_y, min_y + height - 1),
        )
    }

    /// The table of these noise biomes; the rest follows from them.
    fn of(
        min_quart: [i32; 3],
        y_size: usize,
        (noise, distinct): (Vec<u16>, Vec<Arc<str>>),
        zoom_seed: i64,
        (min_y, max_y): (i32, i32),
    ) -> Self {
        let uniform = uniform_cells(&noise, y_size);
        Self {
            min_quart,
            y_size,
            jitters: Jitters::new(zoom_seed, min_quart, y_size, &uniform),
            uniform,
            noise,
            zoom_seed,
            distinct,
            min_y,
            max_y,
        }
    }

    fn index(&self, qx: i32, qy: i32, qz: i32) -> usize {
        java::index(qx * 6 + qz) * self.y_size + java::index(qy)
    }

    /// The biome of a quart of the table.
    fn named(&self, quart: usize) -> Arc<str> {
        Arc::clone(&self.distinct[usize::from(self.noise[quart])])
    }

    /// The biome of the block, with Y clamped to the chunk.
    #[must_use]
    pub fn biome(&self, x: i32, y: i32, z: i32) -> Arc<str> {
        let y = y.clamp(self.min_y, self.max_y);
        let (abs_x, abs_y, abs_z) = (x - 2, y - 2, z - 2);
        let parent = [
            (abs_x >> 2) - self.min_quart[0],
            (abs_y >> 2) - self.min_quart[1],
            (abs_z >> 2) - self.min_quart[2],
        ];
        // Most blocks have one biome all around, whichever quart the jitter picks.
        let own = self.index(parent[0], parent[1], parent[2]);
        if self.uniform[own] {
            return self.named(own);
        }
        let fract = [
            f64::from(abs_x & 3) / 4.0,
            f64::from(abs_y & 3) / 4.0,
            f64::from(abs_z & 3) / 4.0,
        ];
        let (mut best, mut min_distance) = (0, f64::INFINITY);
        for i in 0..8 {
            let even = [i & 4 == 0, i & 2 == 0, i & 1 == 0];
            let corner = |a: usize| if even[a] { parent[a] } else { parent[a] + 1 };
            let distance = |a: usize| if even[a] { fract[a] } else { fract[a] - 1.0 };
            let j = self.jitters.at(self.index(corner(0), corner(1), corner(2)));
            let (dx, dy, dz) = (distance(0) + j[0], distance(1) + j[1], distance(2) + j[2]);
            let next = dx * dx + dy * dy + dz * dz;
            if min_distance > next {
                best = i;
                min_distance = next;
            }
        }
        let pick = |bit: i32, a: usize| {
            if best & bit == 0 {
                parent[a]
            } else {
                parent[a] + 1
            }
        };
        self.named(self.index(pick(4, 0), pick(2, 1), pick(1, 2)))
    }
}
