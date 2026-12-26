//! A density function over a chunk, sampled one cell at a time and only where a block asks.
//! The values are those of the volume path over the whole chunk.

use crate::density::{Bounds, Sampled, Sampler};
use crate::math::java;
use crate::volume::Volume;
use alloc::vec::Vec;

/// Blocks along each axis of a cell: the cells that the overworld's functions upscale.
const CELL: [usize; 3] = [4, 8, 4];

#[derive(Clone)]
enum Cell {
    Unknown,
    /// No value in it is above zero.
    Skipped,
    Values(Vec<f32>),
}

/// The offset of `at` from `min`, when it is one of `size` blocks from there.
#[inline]
fn inside(at: i32, min: i32, size: usize) -> Option<usize> {
    usize::try_from(at - min).ok().filter(|i| *i < size)
}

/// The lazily filled cells of one function over one chunk.
pub(super) struct Cells {
    sampler: Sampler,
    volume: Volume,
    filled: Vec<Cell>,
    /// The cells along Y and along Z.
    rows_and_depth: [usize; 2],
    bounds: Option<Bounds>,
    /// The last skipped cell that was asked for, with the skipped cells under it that are
    /// already known. Readers walk down columns, so the next blocks are mostly in it, and
    /// are answered without working out their cell again.
    zero: Volume,
}

impl Cells {
    pub(super) fn new(sampler: Sampler, volume: Volume) -> Self {
        let count = [volume.size_x, volume.size_y, volume.size_z]
            .iter()
            .zip(CELL)
            .map(|(size, cell)| size.div_ceil(cell))
            .product();
        Self {
            sampler,
            volume,
            filled: vec![Cell::Unknown; count],
            rows_and_depth: [
                volume.size_y.div_ceil(CELL[1]),
                volume.size_z.div_ceil(CELL[2]),
            ],
            bounds: None,
            zero: Volume::new([0; 3], [0; 3]),
        }
    }

    /// For a reader to which every value of zero or less is the same: cells where the
    /// bounds show that there is nothing else are not computed, and read as zero.
    pub(super) fn skipping_non_positive(mut self) -> Self {
        self.bounds = Some(Bounds::new(self.sampler.clone(), self.volume));
        self
    }

    /// The lowest and the highest Y outside which the bounds of the layers of cells show
    /// that the volume holds nothing above zero, or `None` when no layer holds anything.
    /// An end that reaches the edge of the volume is open: the bounds say nothing past it.
    /// Without bounds or blocks, every Y.
    fn positive_band(&mut self) -> Option<(i32, i32)> {
        let v = self.volume;
        let Some(bounds) = self.bounds.as_mut().filter(|_| v.size() > 0) else {
            return Some((i32::MIN, i32::MAX));
        };
        let height = CELL[1];
        let layer = |iy: usize| {
            let size = [v.size_x, height.min(v.size_y - iy), v.size_z];
            Volume::new(size, [v.min_x, v.block_y(iy), v.min_z])
        };
        let mut positive = (0..v.size_y)
            .step_by(height)
            .filter(|&iy| bounds.upper(&layer(iy)) > 0.0);
        let first = positive.next()?;
        let last = positive.next_back().unwrap_or(first);
        let lo = if first == 0 {
            i32::MIN
        } else {
            v.block_y(first)
        };
        let hi = if last + height >= v.size_y {
            i32::MAX
        } else {
            v.block_y(last + height - 1)
        };
        Some((lo, hi))
    }

    /// [`Self::positive_band`], sharing the noises that its bounds sample with the other
    /// functions of the chunk.
    pub(super) fn positive_band_with(&mut self, noises: &mut Sampled) -> Option<(i32, i32)> {
        if let Some(bounds) = self.bounds.as_mut() {
            bounds.take_noises(noises);
        }
        let band = self.positive_band();
        if let Some(bounds) = self.bounds.as_mut() {
            bounds.give_noises(noises);
        }
        band
    }

    #[inline]
    pub(super) fn get(&mut self, x: i32, y: i32, z: i32) -> f32 {
        let zero = &self.zero;
        if inside(y, zero.min_y, zero.size_y).is_some()
            && inside(x, zero.min_x, zero.size_x).is_some()
            && inside(z, zero.min_z, zero.size_z).is_some()
        {
            return 0.0;
        }
        self.look_up(x, y, z)
    }

    fn look_up(&mut self, x: i32, y: i32, z: i32) -> f32 {
        let v = self.volume;
        let (Some(ix), Some(iy), Some(iz)) = (
            inside(x, v.min_x, v.size_x),
            inside(y, v.min_y, v.size_y),
            inside(z, v.min_z, v.size_z),
        ) else {
            return self.sampler.sample_value(x, y, z);
        };
        let [cx, cy, cz] = CELL;
        let [rows, along_z] = self.rows_and_depth;
        let index = iy / cy + (iz / cz + ix / cx * along_z) * rows;
        // Every solid block asks, and most cells are skipped: nothing else is worked out
        // for them.
        if matches!(self.filled[index], Cell::Unknown) {
            let cell = self.cell_volume(ix - ix % cx, iy - iy % cy, iz - iz % cz);
            self.filled[index] = self.fill(&cell);
        }
        match &self.filled[index] {
            Cell::Values(values) => {
                // `Volume::index` of the cell, which is smaller at the edge of the chunk.
                let depth = cz.min(v.size_z - (iz - iz % cz));
                let height = cy.min(v.size_y - (iy - iy % cy));
                values[iy % cy + (iz % cz + ix % cx * depth) * height]
            }
            Cell::Unknown | Cell::Skipped => {
                let below = self.filled[index - iy / cy..index]
                    .iter()
                    .rev()
                    .take_while(|c| matches!(c, Cell::Skipped))
                    .count();
                let mut zero = self.cell_volume(ix - ix % cx, iy - iy % cy, iz - iz % cz);
                zero.min_y -= java::count(below * cy);
                zero.size_y += below * cy;
                self.zero = zero;
                0.0
            }
        }
    }

    fn cell_volume(&self, ix: usize, iy: usize, iz: usize) -> Volume {
        let v = self.volume;
        let [cx, cy, cz] = CELL;
        Volume::new(
            [
                cx.min(v.size_x - ix),
                cy.min(v.size_y - iy),
                cz.min(v.size_z - iz),
            ],
            [v.block_x(ix), v.block_y(iy), v.block_z(iz)],
        )
    }

    fn fill(&mut self, cell: &Volume) -> Cell {
        if self.bounds.as_mut().is_some_and(|b| b.upper(cell) <= 0.0) {
            return Cell::Skipped;
        }
        let mut values = vec![0.0; cell.size()];
        self.sampler.sample_volume(&mut values, cell);
        Cell::Values(values)
    }
}
