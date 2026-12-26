//! The size of the terrain that the provider keeps.

use orewyn::chunks::provider::{WorldCtx, WorldGenerator};
use orewyn::chunks::{Dimension, Preset, Status};

use super::super::VanillaGenerator;
use super::{empty_in, setup};
use crate::features::PackedChunk;

/// What the packed form of the terrain chunk at `pos` holds, in bytes.
fn kept_bytes(g: &VanillaGenerator, seed: i64, pos: (i32, i32)) -> i64 {
    let terrain = g
        .terrain
        .get_or_make(&None, (seed, true, pos), || Err("not made".into()))
        .unwrap();
    let chunk = terrain.unpack(Vec::new());
    let mut packed = None;
    let counted = allocation_counter::measure(|| packed = Some(PackedChunk::new(&chunk)));
    counted.bytes_current
}

#[test]
fn a_packed_overworld_chunk_is_under_20_kib() {
    let Some((g, blocks, biomes)) = setup() else {
        eprintln!("skipped: no data/vanilla (run `cargo xtask extract-data`)");
        return;
    };
    for (seed, x, z) in [
        (1, 0, 0),
        (1, 3, -2),
        (1, 40, 17),
        (1, -700, 900),
        (12345, 5, -3),
    ] {
        let world = WorldCtx {
            world: "minecraft:overworld".into(),
            seed,
            structures: true,
            dimension: "minecraft:overworld".into(),
            preset: Preset::Normal,
        };
        let chunk = empty_in(Dimension::OVERWORLD, &blocks, &biomes, x, z);
        g.generate(&world, chunk, Status::Features, &[]).unwrap();
        let bytes = kept_bytes(&g, seed, (x, z));
        assert!(
            bytes < 20 * 1024,
            "chunk {x} {z} of seed {seed}: {bytes} bytes"
        );
    }
}
