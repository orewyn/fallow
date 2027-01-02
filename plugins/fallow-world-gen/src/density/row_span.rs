//! The rows of a volume that a branch of a choice is computed over.

use crate::volume::Volume;

/// A run of rows of a volume.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RowSpan {
    first: usize,
    len: usize,
    /// The rows of the volume that the run is of.
    size_y: usize,
}

impl RowSpan {
    pub(super) fn all(size_y: usize) -> Self {
        Self {
            first: 0,
            len: size_y,
            size_y,
        }
    }

    /// From the first to the last row that holds a point where `picks`, laid out as a
    /// volume, has `picked`. It has two rows at least where the volume has them: one row
    /// alone is sampled another way by `find_top_surface` and by an `upscale`.
    pub(super) fn of(picks: &[usize], picked: usize, size_y: usize) -> Self {
        let (mut first, mut last) = (size_y, 0);
        for column in picks.chunks_exact(size_y) {
            let mine = |p: &usize| *p == picked;
            if let Some(low) = column.iter().position(mine) {
                first = first.min(low);
                last = last.max(column.iter().rposition(mine).unwrap_or(low));
            }
        }
        if first > last {
            return Self::all(size_y);
        }
        if first == last {
            last = (last + 1).min(size_y - 1);
            first = last.saturating_sub(1);
        }
        Self {
            first,
            len: last - first + 1,
            size_y,
        }
    }

    /// The part of `volume` that these rows are.
    pub(super) fn volume(self, volume: &Volume) -> Volume {
        Volume {
            size_y: self.len,
            min_y: volume.block_y(self.first),
            ..*volume
        }
    }

    /// Where the values over [`Self::volume`] hold the point at `index` of the whole
    /// volume, which must be in these rows.
    pub(super) fn index(self, index: usize) -> usize {
        index / self.size_y * self.len + (index % self.size_y - self.first)
    }
}
