//! Carving an ellipsoid, and whether a carver can reach a chunk.

use core::ops::RangeInclusive;

use super::mask::CarverOutput;
use crate::math::{floor, java};

/// A chunk position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChunkPos {
    /// The chunk X.
    pub x: i32,
    /// The chunk Z.
    pub z: i32,
}

impl ChunkPos {
    /// The lowest block X of the chunk.
    #[must_use]
    pub fn min_block_x(self) -> i32 {
        self.x << 4
    }

    /// The lowest block Z of the chunk.
    #[must_use]
    pub fn min_block_z(self) -> i32 {
        self.z << 4
    }

    /// The block X at `offset` in the chunk.
    #[must_use]
    pub fn block_x(self, offset: i32) -> i32 {
        (self.x << 4) + offset
    }

    /// The block Z at `offset` in the chunk.
    #[must_use]
    pub fn block_z(self, offset: i32) -> i32 {
        (self.z << 4) + offset
    }
}

/// Which points of the ellipsoid stay solid. `xd`, `yd` and `zd` are a
/// block's distances from the centre, in radii.
#[derive(Clone, Copy, Debug)]
pub enum Skip<'a> {
    /// A cave's: below the floor level, or outside the ellipsoid.
    Floor(f64),
    /// A canyon's: a width factor for each Y from one above `min_y`.
    Widths {
        /// The squared width factors.
        widths: &'a [f32],
        /// The lowest Y of the world.
        min_y: i32,
    },
}

impl Skip<'_> {
    /// Carves what stays of `ys` in one column, from the top down.
    fn carve_column(
        self,
        (x, z): (i32, i32),
        (xd, zd): (f64, f64),
        ys: RangeInclusive<i32>,
        yd: impl Fn(i32) -> f64,
        output: &mut dyn CarverOutput,
    ) {
        match self {
            // What a cave carves of a column is one run of blocks (`yd` only rises with Y),
            // so only its two ends are searched for.
            Self::Floor(floor_level) => {
                let carved = |&world_y: &i32| {
                    let yd = yd(world_y);
                    !(yd <= floor_level || xd * xd + yd * yd + zd * zd >= 1.0)
                };
                if let Some(high) = ys.clone().rev().find(carved) {
                    let low = (*ys.start()..high).find(carved).unwrap_or(high);
                    output.carve_span(x, z, low, high);
                }
            }
            Self::Widths { widths, min_y } => {
                for world_y in ys.rev() {
                    let yd = yd(world_y);
                    let width = f64::from(widths[java::index(world_y - min_y) - 1]);
                    let skipped = (xd * xd + zd * zd) * width + yd * yd / 6.0 >= 1.0;
                    if !skipped {
                        output.carve(x, world_y, z);
                    }
                }
            }
        }
    }
}

/// Carves every block inside the ellipsoid that the checker keeps.
#[allow(clippy::too_many_arguments, reason = "vanilla's signature")]
pub fn carve_ellipsoid(
    chunk: ChunkPos,
    x: f64,
    y: f64,
    z: f64,
    horizontal_radius: f64,
    vertical_radius: f64,
    output: &mut dyn CarverOutput,
    skip: Skip<'_>,
) {
    let center_x = f64::from(chunk.block_x(8));
    let center_z = f64::from(chunk.block_z(8));
    let max_delta = 16.0 + horizontal_radius * 2.0;
    if (x - center_x).abs() > max_delta || (z - center_z).abs() > max_delta {
        return;
    }
    let chunk_min_x = chunk.min_block_x();
    let chunk_min_z = chunk.min_block_z();
    let min_x = (floor(x - horizontal_radius) - chunk_min_x - 1).max(0);
    let max_x = (floor(x + horizontal_radius) - chunk_min_x).min(15);
    let min_y = (floor(y - vertical_radius) - 1).max(output.min_y());
    let max_y = (floor(y + vertical_radius) + 1).min(output.max_y());
    let min_z = (floor(z - horizontal_radius) - chunk_min_z - 1).max(0);
    let max_z = (floor(z + horizontal_radius) - chunk_min_z).min(15);
    for xi in min_x..=max_x {
        let xd = (f64::from(chunk.block_x(xi)) + 0.5 - x) / horizontal_radius;
        for zi in min_z..=max_z {
            let zd = (f64::from(chunk.block_z(zi)) + 0.5 - z) / horizontal_radius;
            if xd * xd + zd * zd >= 1.0 {
                continue;
            }
            let yd = |world_y: i32| (f64::from(world_y) - 0.5 - y) / vertical_radius;
            skip.carve_column((xi, zi), (xd, zd), min_y + 1..=max_y, yd, output);
        }
    }
}

/// Whether a tunnel at this step can still touch the chunk.
#[must_use]
pub fn can_reach(chunk: ChunkPos, x: f64, z: f64, step: i32, total: i32, thickness: f32) -> bool {
    let xd = x - f64::from(chunk.block_x(8));
    let zd = z - f64::from(chunk.block_z(8));
    let remaining = f64::from(total - step);
    let rr = f64::from(thickness + 2.0 + 16.0);
    xd * xd + zd * zd - remaining * remaining <= rr * rr
}
