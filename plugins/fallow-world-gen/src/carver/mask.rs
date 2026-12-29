//! What carvers write: the carving mask.

use crate::math::java;
use crate::terrain::Block;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

/// Where a carver writes: block offsets inside the chunk, and a Y range.
pub trait CarverOutput {
    /// `carve(x, y, z)`: `x` and `z` are 0 to 15.
    fn carve(&mut self, x: i32, y: i32, z: i32);
    /// Carves Y `low..=high` of one column, from the top down.
    fn carve_span(&mut self, x: i32, z: i32, low: i32, high: i32) {
        for y in (low..=high).rev() {
            self.carve(x, y, z);
        }
    }
    /// The lowest Y a carver may write.
    fn min_y(&self) -> i32;
    /// The highest Y a carver may write.
    fn max_y(&self) -> i32;
}

/// One bit for each block of a chunk column range.
#[derive(Clone, Debug)]
pub struct CarvingMask {
    min_y: i32,
    max_y: i32,
    height: usize,
    bits: Vec<u64>,
    /// The IDs of the blocks that no carver removes.
    uncarvable: Arc<BTreeSet<String>>,
}

impl CarvingMask {
    /// An empty mask for Y `min_y..=max_y`.
    #[must_use]
    pub fn new(min_y: i32, max_y: i32) -> Self {
        let height = java::index((max_y - min_y + 1).max(0));
        Self {
            min_y,
            max_y,
            height,
            bits: vec![0; (256 * height).div_ceil(64)],
            uncarvable: Arc::default(),
        }
    }

    fn index(&self, x: i32, y: i32, z: i32) -> usize {
        java::index(z + (x << 4)) * self.height + java::index(y - self.min_y)
    }

    /// Whether any block is carved.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.bits.iter().all(|w| *w == 0)
    }

    /// False outside the mask's Y range.
    #[must_use]
    pub fn is_carved(&self, x: i32, y: i32, z: i32) -> bool {
        if y < self.min_y || y > self.max_y {
            return false;
        }
        let i = self.index(x, y, z);
        self.bits[i / 64] >> (i % 64) & 1 == 1
    }

    /// `false` if no block of column `(x, z)` is carved; `true` says only that one may be.
    #[must_use]
    pub(crate) fn may_carve_column(&self, x: i32, z: i32) -> bool {
        let start = self.index(x, self.min_y, z);
        let words = start / 64..(start + self.height).div_ceil(64);
        self.bits[words].iter().any(|w| *w != 0)
    }

    /// Has [`Self::spares`] answer for the blocks of `uncarvable`.
    pub(crate) fn set_uncarvable(&mut self, uncarvable: Arc<BTreeSet<String>>) {
        self.uncarvable = uncarvable;
    }

    /// Whether `block` stays where a carver writes, as `#minecraft:uncarvable` says.
    pub(crate) fn spares(&self, block: Block) -> bool {
        self.uncarvable.contains(block.name())
    }

    /// Drops every block of the mask that `keep` refuses.
    pub fn retain(&mut self, keep: impl Fn(i32, i32, i32) -> bool) {
        for (x, z) in (0..16).flat_map(|x| (0..16).map(move |z| (x, z))) {
            for y in self.min_y..=self.max_y {
                if self.is_carved(x, y, z) && !keep(x, y, z) {
                    let i = self.index(x, y, z);
                    self.bits[i / 64] &= !(1 << (i % 64));
                }
            }
        }
    }

    /// How many blocks are carved.
    #[must_use]
    pub fn count(&self) -> usize {
        self.bits.iter().map(|w| w.count_ones() as usize).sum()
    }
}

impl CarverOutput for CarvingMask {
    fn carve(&mut self, x: i32, y: i32, z: i32) {
        let i = self.index(x, y, z);
        self.bits[i / 64] |= 1 << (i % 64);
    }

    /// A column's bits are adjacent, so a span is set a word at a time.
    fn carve_span(&mut self, x: i32, z: i32, low: i32, high: i32) {
        let mut bit = self.index(x, low, z);
        let end = bit + java::index(high - low) + 1;
        while bit < end {
            let count = (end - bit).min(64 - bit % 64);
            self.bits[bit / 64] |= (u64::MAX >> (64 - count)) << (bit % 64);
            bit += count;
        }
    }

    fn min_y(&self) -> i32 {
        self.min_y
    }

    fn max_y(&self) -> i32 {
        self.max_y
    }
}
