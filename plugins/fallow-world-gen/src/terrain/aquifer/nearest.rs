//! The four aquifer centres nearest to a block.
//!
//! All blocks of a box of 16 by 12 by 16 have the same twelve candidates, and the fill walks
//! such a box block after block, so the candidates are kept for the next block. A column is
//! walked from block to block too, so the horizontal part of each distance is kept with them.

use super::FluidStatus;
use super::noise_based::{NoiseBasedAquifer, grid_x, grid_y};
use crate::math::java;
use crate::terrain::Block;

/// Whether all twelve centres have one status.
#[derive(Default)]
enum Shared {
    #[default]
    Unasked,
    One(FluidStatus),
    Differs,
}

/// The twelve candidate centres of one anchor cell, in vanilla's order.
#[derive(Default)]
pub(super) struct Candidates {
    anchor: Option<[i32; 3]>,
    /// The `[x, z]` that `flat` is for.
    column: Option<[i32; 2]>,
    /// For each centre, the key of `nearest` without the vertical part of the distance.
    flat: [u32; 12],
    x: [i32; 12],
    y: [i32; 12],
    z: [i32; 12],
    index: [usize; 12],
    shared: Shared,
}

impl NoiseBasedAquifer {
    /// The squared distances to the four nearest centres, nearest first, and their places in
    /// the grid.
    pub(super) fn nearest(&mut self, bx: i32, by: i32, bz: i32) -> ([i32; 4], [usize; 4]) {
        self.seek(bx, by, bz);
        if self.candidates.column != Some([bx, bz]) {
            self.candidates.flatten(bx, bz);
        }
        let c = &self.candidates;
        let mut best = [u32::MAX; 4];
        for (&flat, &y) in c.flat.iter().zip(&c.y) {
            let dy = y - by;
            let mut key = flat + ((dy * dy).cast_unsigned() << 4);
            // Keys are all different, so one past the fourth changes nothing.
            if key < best[3] {
                for slot in &mut best {
                    let nearer = key.min(*slot);
                    key = key.max(*slot);
                    *slot = nearer;
                }
            }
        }
        (
            best.map(|key| (key >> 4).cast_signed()),
            best.map(|key| c.index[15 - (key & 15) as usize]),
        )
    }

    /// Makes the candidates those of the block.
    fn seek(&mut self, bx: i32, by: i32, bz: i32) {
        let anchor = [grid_x(bx - 5), grid_y(by + 1), grid_x(bz - 5)];
        if self.candidates.anchor != Some(anchor) {
            self.gather(anchor);
        }
    }

    /// The fluid of a gap whose twelve candidate centres all have one status, which is most
    /// gaps. Then neither the distances nor the pressures matter: equal statuses push with 0,
    /// and no update is needed. `None` where they differ, and for water over lava, whose
    /// update depends on the distances.
    pub(super) fn settled(&mut self, bx: i32, by: i32, bz: i32) -> Option<Block> {
        self.seek(bx, by, bz);
        if matches!(self.candidates.shared, Shared::Unasked) {
            self.candidates.shared = self.ask_shared();
        }
        let Shared::One(status) = &self.candidates.shared else {
            return None;
        };
        let fluid = status.at(by);
        (!(fluid.is_water() && self.lies_on_lava(bx, by, bz))).then_some(fluid)
    }

    /// Stops at the first centre that differs, so that no further one is computed for this.
    fn ask_shared(&mut self) -> Shared {
        let [first, rest @ ..] = self.candidates.index;
        let status = self.status(first);
        if rest.into_iter().all(|index| self.status(index) == status) {
            Shared::One(status)
        } else {
            Shared::Differs
        }
    }

    fn gather(&mut self, anchor: [i32; 3]) {
        let mut i = 0;
        for x1 in 0..=1 {
            for y1 in -1..=1 {
                for z1 in 0..=1 {
                    let (gx, gy, gz) = (anchor[0] + x1, anchor[1] + y1, anchor[2] + z1);
                    let index = self.index(gx, gy, gz);
                    let [x, y, z] = self.location(index, gx, gy, gz);
                    let c = &mut self.candidates;
                    (c.x[i], c.y[i], c.z[i], c.index[i]) = (x, y, z, index);
                    i += 1;
                }
            }
        }
        self.candidates.anchor = Some(anchor);
        self.candidates.column = None;
        self.candidates.shared = Shared::Unasked;
    }
}

impl Candidates {
    /// A distance and, below it, the order in which vanilla's loop saw the centre,
    /// reversed: of equal distances the later one is nearer. The distances of neighbouring
    /// cells are far below the 28 bits that are left.
    fn flatten(&mut self, bx: i32, bz: i32) {
        for (i, flat) in self.flat.iter_mut().enumerate() {
            let (dx, dz) = (self.x[i] - bx, self.z[i] - bz);
            let distance = dx * dx + dz * dz;
            *flat = (distance.cast_unsigned() << 4) | (15 - java::count(i).cast_unsigned());
        }
        self.column = Some([bx, bz]);
    }
}
