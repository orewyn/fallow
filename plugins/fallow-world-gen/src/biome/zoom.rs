//! The biome of every block of a chunk: vanilla's `CachedChunkBiomeResolver`, which
//! picks, for each block, the nearest of the eight surrounding noise biomes after jittering
//! each by a hash of the world seed (`BiomeManager`'s fuzzy zoom).

use alloc::vec::Vec;
mod fill;
#[cfg(test)]
mod fill_tests;
mod wire;

use crate::math::java;
use alloc::sync::Arc;

use sha2::{Digest, Sha256};

/// `LinearCongruentialGenerator.next`.
fn lcg(rval: i64, c: i64) -> i64 {
    rval.wrapping_mul(
        rval.wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407),
    )
    .wrapping_add(c)
}

/// `BiomeManager.obfuscateSeed`: the first eight bytes, little endian, of the SHA-256 of
/// the seed as a little endian long (Guava's `hashLong`).
#[must_use]
pub fn obfuscate_seed(seed: i64) -> i64 {
    let digest = Sha256::digest(seed.to_le_bytes());
    let mut first = [0_u8; 8];
    first.copy_from_slice(&digest[..8]);
    i64::from_le_bytes(first)
}

/// `BiomeManager.getFiddle`.
fn fiddle(rval: i64) -> f64 {
    let uniform = f64::from(java::l2i((rval >> 24).rem_euclid(1024))) / 1024.0;
    (uniform - 0.5) * 0.9
}

/// The three jitters of a quart cell (`prepareFiddleSeed` and `nextFiddleSeed`).
fn fiddles(seed: i64, qx: i32, qy: i32, qz: i32) -> [f64; 3] {
    let (x, y, z) = (i64::from(qx), i64::from(qy), i64::from(qz));
    let mut s = lcg(seed, x);
    s = lcg(s, y);
    s = lcg(s, z);
    s = lcg(s, x);
    s = lcg(s, y);
    s = lcg(s, z);
    let mut out = [0.0; 3];
    for slot in &mut out {
        *slot = fiddle(s);
        s = lcg(s, seed);
    }
    out
}

/// For each quart of `noise`, whether it and the seven quarts after it, one step along
/// each axis, have the same biome. `false` for the last quart of an axis.
fn uniform_cells(noise: &[Arc<str>], y_size: usize) -> Vec<bool> {
    let same = |i: usize, j: usize| Arc::ptr_eq(&noise[i], &noise[j]) || noise[i] == noise[j];
    let (step_x, step_z) = (6 * y_size, y_size);
    // One axis at a time: a pair along Y, then two pairs along Z, then two squares along X.
    // Each pass reads only itself and later quarts, so it can write in place.
    let mut uniform: Vec<bool> = (0..noise.len())
        .map(|i| i % y_size + 1 < y_size && same(i, i + 1))
        .collect();
    for i in 0..noise.len() {
        uniform[i] = i / step_z % 6 < 5 && uniform[i] && uniform[i + step_z] && same(i, i + step_z);
    }
    for i in 0..noise.len() {
        uniform[i] = i / step_x < 5 && uniform[i] && uniform[i + step_x] && same(i, i + step_x);
    }
    uniform
}

/// The jitters of the quarts that a block can choose between: the corners of each parent
/// quart that is not `uniform`. The others are never read and stay NaN.
fn corner_fiddles(
    seed: i64,
    [min_x, min_y, min_z]: [i32; 3],
    y_size: usize,
    uniform: &[bool],
) -> Vec<[f64; 3]> {
    let (step_x, step_z) = (6 * y_size, y_size);
    let mut out = vec![[f64::NAN; 3]; uniform.len()];
    for (x, z) in (0..5).flat_map(|x| (0..5).map(move |z| (x, z))) {
        for y in 0..y_size - 1 {
            let parent = java::index(x * 6 + z) * y_size + y;
            if uniform[parent] {
                continue;
            }
            for corner in 0..8 {
                let (dx, dy, dz) = (corner >> 2, corner >> 1 & 1, corner & 1);
                let at =
                    parent + java::index(dx) * step_x + java::index(dz) * step_z + java::index(dy);
                if out[at][0].is_nan() {
                    let qy = min_y + java::count(y) + dy;
                    out[at] = fiddles(seed, min_x + x + dx, qy, min_z + z + dz);
                }
            }
        }
    }
    out
}

/// Appends to `seen` the biomes that it does not have yet. The names of one generator are
/// shared, so the text is compared only where no pointer matches.
pub(crate) fn add_distinct(seen: &mut Vec<Arc<str>>, biomes: &[Arc<str>]) {
    for b in biomes {
        if !seen.iter().any(|s| Arc::ptr_eq(s, b)) && !seen.iter().any(|s| **s == **b) {
            seen.push(Arc::clone(b));
        }
    }
}

/// The noise biomes around a chunk (a margin of one quart on each side) and their jitters.
pub struct ChunkBiomes {
    min_quart: [i32; 3],
    y_size: usize,
    noise: Vec<Arc<str>>,
    /// The biomes of `noise`, each once, in order of first appearance.
    distinct: Vec<Arc<str>>,
    fiddle: Vec<[f64; 3]>,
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
        for x in 0..6 {
            for z in 0..6 {
                for y in 0..java::count(y_size) {
                    let (qx, qy, qz) = (min_quart[0] + x, min_quart[1] + y, min_quart[2] + z);
                    noise.push(noise_biome(qx, qy, qz));
                }
            }
        }
        Self::of(
            min_quart,
            y_size,
            noise,
            zoom_seed,
            (min_y, min_y + height - 1),
        )
    }

    /// The table of these noise biomes; the rest follows from them.
    fn of(
        min_quart: [i32; 3],
        y_size: usize,
        noise: Vec<Arc<str>>,
        zoom_seed: i64,
        (min_y, max_y): (i32, i32),
    ) -> Self {
        let uniform = uniform_cells(&noise, y_size);
        let mut distinct = Vec::new();
        add_distinct(&mut distinct, &noise);
        Self {
            min_quart,
            y_size,
            fiddle: corner_fiddles(zoom_seed, min_quart, y_size, &uniform),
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

    /// `ChunkAccess.getBiome`: the biome of the block, with Y clamped to the chunk.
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
            return Arc::clone(&self.noise[own]);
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
            let j = self.fiddle[self.index(corner(0), corner(1), corner(2))];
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
        Arc::clone(&self.noise[self.index(pick(4, 0), pick(2, 1), pick(1, 2))])
    }
}
