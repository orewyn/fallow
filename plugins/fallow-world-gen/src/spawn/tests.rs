//! The spawn search.

use super::{HeightmapKind, SpawnColumns, spawn_pos_in_chunk, spiral_chunk_offsets};

#[test]
fn spiral_starts_at_the_origin_and_covers_the_square() {
    let offsets = spiral_chunk_offsets();
    assert_eq!(offsets[..4], [(0, 0), (1, 0), (1, 1), (0, 1)]);
    assert_eq!(offsets.len(), 121);
    let mut sorted = offsets;
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), 121);
}

/// Flat ground at Y 64, and a lake in the columns with x below 3.
struct Flat;

impl SpawnColumns for Flat {
    fn min_y(&self) -> i32 {
        -64
    }
    fn height(&self, kind: HeightmapKind, x: i32, _: i32) -> i32 {
        match (x < 3, kind) {
            (true, HeightmapKind::OceanFloor) => 60,
            (true, _) => 63,
            (false, _) => 65,
        }
    }
    fn has_fluid(&self, _: i32, _: i32, _: i32) -> bool {
        false
    }
    fn top_face_full(&self, _: i32, y: i32, _: i32) -> bool {
        y <= 64
    }
}

#[test]
fn spawn_in_chunk_skips_water_columns_and_stands_on_the_first_full_block() {
    assert_eq!(spawn_pos_in_chunk(&Flat, 0, 0), Some((3, 65, 0)));
}
