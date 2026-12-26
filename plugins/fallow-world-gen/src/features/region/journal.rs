//! Which blocks of a chunk a decoration has written, and what each held before.

use alloc::vec::Vec;

use crate::features::registry::State;

/// The first write of each index, so that it costs no more than the blocks that were written
/// however often each is.
#[derive(Clone, Default)]
pub(super) struct Journal {
    /// The index and the state before the first write, in the order of the first writes.
    first: Vec<(u32, State)>,
    /// A bit for each index of the chunk that is in `first`; empty until the first write.
    seen: Vec<u64>,
}

impl Journal {
    /// Notes that the block at `at`, of a chunk of `len` blocks, held `old` before a write.
    pub(super) fn note(&mut self, len: usize, at: usize, old: State) {
        if self.seen.is_empty() {
            self.seen.resize(len.div_ceil(64), 0);
        }
        let (word, bit) = (&mut self.seen[at / 64], 1 << (at % 64));
        if *word & bit == 0 {
            *word |= bit;
            self.first
                .push((u32::try_from(at).unwrap_or(u32::MAX), old));
        }
    }

    /// Each written index once, in the order of the indexes, with the state it held.
    pub(super) fn into_sorted(mut self) -> Vec<(u32, State)> {
        self.first.sort_unstable_by_key(|(at, _)| *at);
        self.first
    }
}
