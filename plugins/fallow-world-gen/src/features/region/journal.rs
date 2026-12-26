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
    /// The bits say where each goes, so nothing is compared.
    pub(super) fn into_sorted(self) -> Vec<(u32, State)> {
        // The written indexes below each word of bits.
        let mut below = 0;
        let ranks: Vec<u32> = (self.seen.iter())
            .map(|word| {
                let rank = below;
                below += word.count_ones();
                rank
            })
            .collect();
        let mut sorted = vec![(0, 0); self.first.len()];
        for (at, old) in self.first {
            let (word, bit) = ((at / 64) as usize, at % 64);
            let among = (self.seen[word] & ((1 << bit) - 1)).count_ones();
            sorted[(ranks[word] + among) as usize] = (at, old);
        }
        sorted
    }
}
