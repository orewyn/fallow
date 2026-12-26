//! The blocks a chunk is filled into.

use super::Block;
use crate::math::java;
use alloc::vec::Vec;

/// A chunk's blocks between two heights, and the positions that need a fluid update.
pub struct ChunkBuffer {
    min_y: i32,
    height: usize,
    /// For each block, its place in `palette`: two bytes where a [`Block`] takes eight.
    blocks: Vec<u16>,
    /// The states set so far, air first.
    palette: Vec<Block>,
    /// The state set last and its place, since the fill sets long runs of one state.
    last: (Block, u16),
    /// Block positions marked for post processing (`markPosForPostProcessing`).
    pub post_process: Vec<[i32; 3]>,
}

impl ChunkBuffer {
    /// An all-air chunk of `height` blocks from `min_y`.
    #[must_use]
    pub fn new(min_y: i32, height: usize) -> Self {
        Self {
            min_y,
            height,
            blocks: vec![0; height * 256],
            palette: vec![Block::air()],
            last: (Block::air(), 0),
            post_process: Vec::new(),
        }
    }

    /// The lowest block Y.
    #[must_use]
    pub fn min_y(&self) -> i32 {
        self.min_y
    }

    /// The highest block Y.
    #[must_use]
    pub fn max_y(&self) -> i32 {
        self.min_y + java::count(self.height) - 1
    }

    fn index(&self, x: i32, y: i32, z: i32) -> usize {
        (java::index(y - self.min_y) * 16 + java::index(z & 15)) * 16 + java::index(x & 15)
    }

    /// The block at a position; air outside the heights. Only X and Z modulo 16 count.
    #[must_use]
    pub fn get(&self, x: i32, y: i32, z: i32) -> Block {
        if y < self.min_y || y > self.max_y() {
            return Block::air();
        }
        self.palette[usize::from(self.blocks[self.index(x, y, z)])]
    }

    /// `map` of each block from `min_y` to `max_y`, indexed as this buffer is, air outside
    /// its heights. `map` is asked once for each palette entry, not for each block.
    pub(crate) fn mapped<T: Copy>(
        &self,
        min_y: i32,
        max_y: i32,
        map: impl FnMut(Block) -> T,
    ) -> Vec<T> {
        // Air is the first palette entry.
        let table: Vec<T> = self.palette.iter().copied().map(map).collect();
        let length = java::index(max_y - min_y + 1) * 256;
        let below = (java::index((self.min_y - min_y).max(0)) * 256).min(length);
        let skip = java::index((min_y - self.min_y).max(0)) * 256;
        let inside = self.blocks.get(skip..).unwrap_or_default();
        let mut out = Vec::with_capacity(length);
        out.resize(below, table[0]);
        let inside = inside.iter().take(length - below);
        out.extend(inside.map(|at| table[usize::from(*at)]));
        out.resize(length, table[0]);
        out
    }

    /// Sets a block; ignored outside the heights.
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, z: i32, block: Block) {
        if y >= self.min_y && y <= self.max_y() {
            let i = self.index(x, y, z);
            if self.last.0 != block {
                self.last = (block, self.place(block));
            }
            self.blocks[i] = self.last.1;
        }
    }

    fn place(&mut self, block: Block) -> u16 {
        let at = self.palette.iter().position(|known| *known == block);
        let at = at.unwrap_or_else(|| {
            self.palette.push(block);
            self.palette.len() - 1
        });
        // There are fewer block states than a `u16` counts, about 30,000 in vanilla.
        u16::try_from(at).unwrap_or_default()
    }

    /// `markPosForPostProcessing`.
    pub fn mark(&mut self, x: i32, y: i32, z: i32) {
        self.post_process.push([x, y, z]);
    }
}

#[cfg(test)]
mod tests {
    use super::{Block, ChunkBuffer};
    use crate::math::java;

    #[test]
    fn a_block_reads_back_as_it_was_set() {
        let (stone, dirt) = (Block::new("minecraft:stone"), Block::new("minecraft:dirt"));
        let mut chunk = ChunkBuffer::new(-64, 384);
        for (y, block) in [stone, dirt, stone, Block::air()].into_iter().enumerate() {
            chunk.set(1, java::count(y), 2, block);
            assert_eq!(chunk.get(1, java::count(y), 2), block);
        }
        assert_eq!(chunk.get(1, 0, 2), stone);
        assert_eq!(chunk.get(1, 1, 2), dirt);
        assert_eq!(chunk.get(0, 0, 0), Block::air());
    }

    #[test]
    fn a_mapped_copy_reads_as_the_buffer_does() {
        let stone = Block::new("minecraft:stone");
        let mut chunk = ChunkBuffer::new(0, 32);
        chunk.set(3, 0, 5, stone);
        chunk.set(15, 31, 15, stone);
        for (min_y, max_y) in [(-16, 47), (0, 31), (16, 23), (-32, -17), (48, 63)] {
            let copy = chunk.mapped(min_y, max_y, |block| block);
            let read = (min_y..=max_y)
                .flat_map(|y| (0..256).map(move |i| (i % 16, y, i / 16)))
                .map(|(x, y, z)| chunk.get(x, y, z));
            assert!(copy.into_iter().eq(read), "{min_y}..={max_y}");
        }
    }
}
