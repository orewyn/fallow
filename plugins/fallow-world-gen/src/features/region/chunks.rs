//! The chunks of a region by position, found in constant time.

use crate::math::java;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::ChunkData;

/// The side of the square of chunks that share no table entry. It covers the 13 by 13 chunks
/// that a generated world keeps.
const SIDE: i32 = 16;

/// Every block read and write looks a chunk up, so a table answers for it without a search of
/// the tree, which is left for positions that share an entry or are not loaded.
pub(super) struct Chunks {
    all: Vec<((i32, i32), ChunkData)>,
    /// Where each position is in `all`.
    places: BTreeMap<(i32, i32), usize>,
    /// For each table entry, a place in `all`, or `usize::MAX`.
    table: Vec<usize>,
}

/// The table entry of a position.
fn entry((x, z): (i32, i32)) -> usize {
    java::index((z & (SIDE - 1)) * SIDE + (x & (SIDE - 1)))
}

impl Chunks {
    pub(super) fn new() -> Self {
        Self {
            all: Vec::new(),
            places: BTreeMap::new(),
            table: vec![usize::MAX; java::index(SIDE * SIDE)],
        }
    }

    /// The place of `pos` in `all`.
    fn place(&self, pos: (i32, i32)) -> Option<usize> {
        let near = self.table[entry(pos)];
        match self.all.get(near) {
            Some((at, _)) if *at == pos => Some(near),
            _ => self.places.get(&pos).copied(),
        }
    }

    pub(super) fn get(&self, pos: (i32, i32)) -> Option<&ChunkData> {
        self.place(pos).map(|i| &self.all[i].1)
    }

    pub(super) fn get_mut(&mut self, pos: (i32, i32)) -> Option<&mut ChunkData> {
        self.place(pos).map(|i| &mut self.all[i].1)
    }

    pub(super) fn insert(&mut self, pos: (i32, i32), chunk: ChunkData) {
        if let Some(i) = self.place(pos) {
            self.all[i].1 = chunk;
            return;
        }
        let i = self.all.len();
        self.all.push((pos, chunk));
        self.places.insert(pos, i);
        self.table[entry(pos)] = i;
    }

    pub(super) fn for_each_mut(&mut self, change: impl FnMut(&mut ChunkData)) {
        self.all.iter_mut().map(|(_, chunk)| chunk).for_each(change);
    }

    /// Takes every chunk out.
    pub(super) fn drain(&mut self) -> impl Iterator<Item = ChunkData> + use<> {
        self.places.clear();
        self.table.fill(usize::MAX);
        core::mem::take(&mut self.all)
            .into_iter()
            .map(|(_, chunk)| chunk)
    }

    /// Keeps the chunks for which `keep` is true.
    pub(super) fn retain(&mut self, keep: impl Fn((i32, i32)) -> bool) {
        self.all.retain(|(pos, _)| keep(*pos));
        self.places.clear();
        self.table.fill(usize::MAX);
        for (i, (pos, _)) in self.all.iter().enumerate() {
            self.places.insert(*pos, i);
            self.table[entry(*pos)] = i;
        }
    }
}

#[cfg(test)]
mod tests {
    use alloc::sync::Arc;

    use super::{ChunkData, Chunks};
    use crate::biome::ChunkBiomes;

    fn chunk(state: u16) -> ChunkData {
        let plains: Arc<str> = Arc::from("minecraft:plains");
        let biomes = ChunkBiomes::new((0, 0), (0, 16), 0, |_, _, _| Arc::clone(&plains));
        ChunkData::new(vec![state], Arc::new(biomes))
    }

    #[test]
    fn positions_that_share_a_table_entry_are_kept_apart() {
        let mut chunks = Chunks::new();
        let state = |chunks: &Chunks, pos| chunks.get(pos).map(|c| c.states[0]);
        for (pos, held) in [((1, 1), 1), ((17, 1), 2), ((-15, 1), 3), ((17, 1), 4)] {
            chunks.insert(pos, chunk(held));
        }
        assert_eq!(state(&chunks, (1, 1)), Some(1));
        assert_eq!(state(&chunks, (17, 1)), Some(4));
        assert_eq!(state(&chunks, (-15, 1)), Some(3));
        assert_eq!(state(&chunks, (33, 1)), None);
        chunks.retain(|p| p.0 != 1);
        assert_eq!(state(&chunks, (1, 1)), None);
        assert_eq!(state(&chunks, (17, 1)), Some(4));
        assert_eq!(state(&chunks, (-15, 1)), Some(3));
    }
}
