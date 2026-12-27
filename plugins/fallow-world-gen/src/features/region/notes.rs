//! What a structure piece keeps between the chunks that it is placed in, such as the height it
//! settled on. A piece holds no state of its own, because a served chunk must not depend on
//! what its worker decorated before (ADR-0032): the value is kept in the chunks that the piece
//! meets, and is carried with them from one step to the next.

use alloc::vec::Vec;

use super::Region;

impl Region {
    /// The value kept under `key`, as the chunk being decorated holds it.
    #[must_use]
    pub fn note(&self, key: [i32; 3]) -> Option<[i32; 2]> {
        self.chunk(self.center)?.note(key)
    }

    /// Copies into the chunk being decorated the notes that the chunks around it hold and it
    /// does not: a piece that spans three chunks settles in one and is placed from another that
    /// the first does not reach.
    pub(crate) fn gather_notes(&mut self, (cx, cz): (i32, i32)) {
        let around = (-1..=1).flat_map(|dx| (-1..=1).map(move |dz| (cx + dx, cz + dz)));
        let held: Vec<_> = around
            .filter_map(|at| self.chunk(at))
            .flat_map(|chunk| chunk.notes.iter().map(|(k, v)| (*k, *v)))
            .collect();
        if let Some(chunk) = self.chunk_mut((cx, cz)) {
            for (key, value) in held {
                chunk.notes.entry(key).or_insert(value);
            }
        }
    }

    /// Keeps `value` under `key` in every chunk from `min` to `max` that the region holds.
    pub fn keep_note(
        &mut self,
        key: [i32; 3],
        value: [i32; 2],
        (min, max): ((i32, i32), (i32, i32)),
    ) {
        for x in min.0..=max.0 {
            for z in min.1..=max.1 {
                if let Some(chunk) = self.chunk_mut((x, z)) {
                    chunk.notes.insert(key, value);
                }
            }
        }
    }
}

impl super::ChunkData {
    /// The value kept under `key` in this chunk.
    #[must_use]
    pub fn note(&self, key: [i32; 3]) -> Option<[i32; 2]> {
        self.notes.get(&key).copied()
    }
}
