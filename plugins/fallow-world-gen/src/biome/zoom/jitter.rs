//! The jitters that move the corner of each biome cell, which make the borders of biomes
//! fuzzy.

use alloc::vec::Vec;

use crate::math::java;

/// The next state of the linear congruential generator.
fn lcg(rval: i64, c: i64) -> i64 {
    rval.wrapping_mul(
        rval.wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407),
    )
    .wrapping_add(c)
}

/// The offset of a biome cell's corner, from the seed.
fn fiddle(rval: i64) -> f64 {
    let uniform = f64::from(java::l2i((rval >> 24).rem_euclid(1024))) / 1024.0;
    (uniform - 0.5) * 0.9
}

/// The three jitters of a quart cell.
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

/// The jitters of the quarts that a block can choose between: the corners of each parent
/// quart that is not uniform. Most chunks have few or none, and a chunk is kept for long,
/// so only those are held.
#[derive(Default)]
pub(super) struct Jitters {
    /// For each quart, its place in `held`; empty when every parent quart is uniform.
    pub(super) places: Vec<u16>,
    pub(super) held: Vec<[f64; 3]>,
}

/// A quart without a jitter in [`Jitters::places`].
const NONE: u16 = u16::MAX;

impl Jitters {
    pub(super) fn new(
        seed: i64,
        [min_x, min_y, min_z]: [i32; 3],
        y_size: usize,
        uniform: &[bool],
    ) -> Self {
        let (step_x, step_z) = (6 * y_size, y_size);
        let mut out = Self::default();
        for (x, z) in (0..5).flat_map(|x| (0..5).map(move |z| (x, z))) {
            for y in 0..y_size - 1 {
                let parent = java::index(x * 6 + z) * y_size + y;
                if uniform[parent] {
                    continue;
                }
                if out.places.is_empty() {
                    out.places.resize(uniform.len(), NONE);
                }
                for corner in 0..8 {
                    let (dx, dy, dz) = (corner >> 2, corner >> 1 & 1, corner & 1);
                    let at = parent
                        + java::index(dx) * step_x
                        + java::index(dz) * step_z
                        + java::index(dy);
                    if out.places[at] == NONE {
                        let qy = min_y + java::count(y) + dy;
                        out.places[at] = u16::try_from(out.held.len()).unwrap_or(NONE);
                        let jitter = fiddles(seed, min_x + x + dx, qy, min_z + z + dz);
                        out.held.push(jitter);
                    }
                }
            }
        }
        out.held.shrink_to_fit();
        out
    }

    /// The jitter of a corner of a parent quart that is not uniform.
    pub(super) fn at(&self, quart: usize) -> [f64; 3] {
        self.held[usize::from(self.places[quart])]
    }
}
