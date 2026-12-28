//! The part of the initial spawn search that reads generated
//! chunks: the spiral of chunks around the origin and the first standable column.

use alloc::vec::Vec;
/// The heightmaps that the spawn search reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeightmapKind {
    /// `WORLD_SURFACE`.
    WorldSurface,
    /// `OCEAN_FLOOR`.
    OceanFloor,
    /// `MOTION_BLOCKING`.
    MotionBlocking,
}

/// What the spawn search needs to know about generated chunks.
pub trait SpawnColumns {
    /// The lowest block Y.
    fn min_y(&self) -> i32;
    /// `chunk.getHeight(kind, x, z)`: the Y of the first free block above the column.
    fn height(&self, kind: HeightmapKind, x: i32, z: i32) -> i32;
    /// Whether the block has a fluid state.
    fn has_fluid(&self, x: i32, y: i32, z: i32) -> bool;
    /// Whether the top face of the block is full.
    fn top_face_full(&self, x: i32, y: i32, z: i32) -> bool;
}

/// The spawn position in a level with no ceiling: the position above
/// the first block below the column's top that has a full top face, if the column is not
/// under water.
#[must_use]
pub fn level_respawn_pos(columns: &impl SpawnColumns, x: i32, z: i32) -> Option<(i32, i32, i32)> {
    let top_y = columns.height(HeightmapKind::MotionBlocking, x, z);
    if top_y < columns.min_y() {
        return None;
    }
    let surface = columns.height(HeightmapKind::WorldSurface, x, z);
    if surface <= top_y && surface > columns.height(HeightmapKind::OceanFloor, x, z) {
        return None;
    }
    for y in (columns.min_y()..=top_y + 1).rev() {
        if columns.has_fluid(x, y, z) {
            return None;
        }
        if columns.top_face_full(x, y, z) {
            return Some((x, y + 1, z));
        }
    }
    None
}

/// The first column of the chunk, by X and then Z, with a respawn position.
#[must_use]
pub fn spawn_pos_in_chunk(
    columns: &impl SpawnColumns,
    chunk_x: i32,
    chunk_z: i32,
) -> Option<(i32, i32, i32)> {
    (chunk_x << 4..=(chunk_x << 4) + 15).find_map(|x| {
        (chunk_z << 4..=(chunk_z << 4) + 15).find_map(|z| level_respawn_pos(columns, x, z))
    })
}

/// The chunk offsets that the spawn search tries around the origin chunk, in order: the
/// square spiral of the 121 offsets from -5 to 5.
#[must_use]
pub fn spiral_chunk_offsets() -> Vec<(i32, i32)> {
    spiral(5).collect()
}

/// The columns of a square, from the
/// middle outwards.
pub(crate) fn spiral(radius: i32) -> impl Iterator<Item = (i32, i32)> {
    // East, south, west, north; a leg grows by one after every second turn.
    const TURNS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    let mut at = (0, 0);
    let legs = (0..).flat_map(|leg: usize| core::iter::repeat_n(TURNS[leg % 4], leg / 2 + 1));
    core::iter::once((0, 0))
        .chain(legs.map(move |(dx, dz)| {
            at = (at.0 + dx, at.1 + dz);
            at
        }))
        .take_while(move |(x, z)| x.abs() <= radius && z.abs() <= radius)
}
