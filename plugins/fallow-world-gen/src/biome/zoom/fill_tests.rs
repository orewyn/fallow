//! `fill_section` against `biome`, block for block.

use crate::math::java;
use alloc::sync::Arc;

use super::{ChunkBiomes, obfuscate_seed};

/// A chunk whose noise biomes come from a hash of the quart, with `kinds` different biomes.
fn chunk(cx: i32, cz: i32, min_y: i32, height: i32, kinds: i32) -> ChunkBiomes {
    let names: Vec<Arc<str>> = (0..kinds).map(|k| Arc::from(format!("b{k}"))).collect();
    ChunkBiomes::new(
        (cx, cz),
        (min_y, height),
        obfuscate_seed(7),
        |qx, qy, qz| {
            // Runs of equal biomes along X, so that both the uniform and the mixed path run.
            let h = (qx >> 1)
                .wrapping_mul(31)
                .wrapping_add(qy.wrapping_mul(17))
                .wrapping_add(qz.wrapping_mul(7));
            Arc::clone(&names[h.rem_euclid(kinds) as usize])
        },
    )
}

#[test]
fn a_filled_section_has_the_biome_of_every_block() {
    for (cx, cz, min_y, height, kinds) in [
        (0, 0, -64, 384, 5),
        (-3, 7, -64, 384, 2),
        (1_875_000, -1_875_000, 0, 256, 9),
        (-1, -1, 0, 128, 1),
    ] {
        let biomes = chunk(cx, cz, min_y, height, kinds);
        let values: Vec<usize> = (0..biomes.distinct_biomes().len()).collect();
        for y0 in (min_y..min_y + height).step_by(16) {
            let mut out = vec![usize::MAX; 4096];
            biomes.fill_section(y0, &values, &mut out);
            for (i, picked) in out.iter().enumerate() {
                let (x, y, z) = (
                    java::count(i & 15),
                    java::count(i >> 8),
                    java::count((i >> 4) & 15),
                );
                let want = biomes.biome(cx * 16 + x, y0 + y, cz * 16 + z);
                let got = biomes.distinct_biomes().get(*picked);
                assert_eq!(
                    got,
                    Some(&want),
                    "chunk {cx} {cz}, block {x} {} {z}",
                    y0 + y
                );
            }
        }
    }
}

#[test]
fn a_section_of_one_biome_around_has_that_value_in_every_block() {
    // Two biomes, one above the other.
    let names: [Arc<str>; 2] = [Arc::from("low"), Arc::from("high")];
    let biomes = ChunkBiomes::new((0, 0), (-64, 384), obfuscate_seed(7), |_, qy, _| {
        Arc::clone(&names[usize::from(qy >= 10)])
    });
    let mut whole = 0;
    for y0 in (-64..320).step_by(16) {
        let Some(value) = biomes.section_value(y0, &[1_u32, 2]) else {
            continue;
        };
        let mut out = vec![0; 4096];
        biomes.fill_section(y0, &[1, 2], &mut out);
        assert!(out.iter().all(|&v| v == value), "section at {y0}");
        whole += 1;
    }
    assert_eq!(whole, 23, "all but the section by the border");
}

/// A chunk is kept for long, and most have one biome, which needs no jitters.
#[test]
fn only_a_chunk_of_more_than_one_biome_holds_jitters() {
    assert_eq!(chunk(0, 0, -64, 384, 1).jitters.held.capacity(), 0);
    assert_eq!(chunk(0, 0, -64, 384, 1).jitters.places.capacity(), 0);
    let mixed = chunk(0, 0, -64, 384, 5);
    assert!(!mixed.jitters.held.is_empty());
}
