//! Guards against slowdowns and changed output, by counting and hashing and never by timing.
//!
//! A budget only goes down. When generation gets cheaper, set it a tenth above the new counts,
//! which a failing assert prints.

use alloc::sync::Arc;
use core::fmt::Write as _;

use orewyn::chunks::provider::WorldCtx;
use orewyn::chunks::{Chunk, Preset};
use sha2::{Digest, Sha256};

use super::super::{Served, VanillaGenerator};
use super::{serve_one, setup_stem};
use crate::stem::Stem;

fn world(seed: i64) -> WorldCtx {
    WorldCtx {
        world: "minecraft:overworld".into(),
        seed,
        structures: true,
        dimension: "minecraft:overworld".into(),
        preset: Preset::Normal,
    }
}

/// Every block, biome, heightmap and block entity of a chunk, whatever way they are stored.
fn hash_into(hash: &mut Sha256, chunk: &Chunk) {
    let (x0, z0) = (chunk.pos.x * 16, chunk.pos.z * 16);
    let low = chunk.dimension.min_y;
    for y in low..low + chunk.dimension.height {
        for i in 0..256 {
            let (x, z) = (x0 + i % 16, z0 + i / 16);
            hash.update(chunk.block(x, y, z).unwrap().to_le_bytes());
            hash.update(chunk.biome(x, y, z).unwrap().to_le_bytes());
        }
    }
    hash.update(format!("{:?}", chunk.heightmaps));
    hash.update(format!("{:?}", chunk.block_entities));
    hash.update(format!("{:?}", chunk.entities));
}

fn fingerprint(stem: Stem, chunks: &[(i64, i32, i32)]) -> String {
    let (g, ..) = setup_stem(stem);
    let mut hash = Sha256::new();
    for &(seed, x, z) in chunks {
        hash_into(&mut hash, &serve_one(&g, &world(seed), (x, z)));
    }
    let mut hex = String::new();
    for byte in hash.finalize() {
        write!(hex, "{byte:02x}").unwrap();
    }
    hex
}

/// The outcome of generation stays the same. A change of these values is a change of the
/// world: only a fix towards vanilla may make one.
#[test]
fn generated_chunks_are_those_of_the_fingerprint() {
    let got = [
        fingerprint(
            Stem::OVERWORLD,
            &[
                (1, 0, 0),
                (1, 3, -2),
                (1, 40, 17),
                (1, -700, 900),
                (12345, 5, -3),
            ],
        ),
        fingerprint(Stem::NETHER, &[(1, 0, 0), (1, -9, 31)]),
        fingerprint(Stem::END, &[(1, 0, 0), (1, 80, -75)]),
    ];
    assert_eq!(
        got,
        [
            "fcd21f158ca9bae26ec56eba47f0067b137731b2ae4ea27d7f0383e80ff8110a",
            "d2c432edc41bfa65cb6a93ee9fd5535074937022ec86d68a36556e7c498869d7",
            "d565cc7c2df858924e8e71ee006e80e669189160fe5c654e363df95ac7009270",
        ]
    );
}

/// The square of `side` chunks that starts at `(at, at)`.
fn square(at: i32, side: i32) -> impl Iterator<Item = (i32, i32)> {
    (at..at + side).flat_map(move |x| (at..at + side).map(move |z| (x, z)))
}

/// What serving a square cost, for each chunk.
#[derive(Debug)]
struct Cost {
    allocations: u64,
    bytes: u64,
}

fn cost(g: &VanillaGenerator, at: i32, side: i32) -> Cost {
    let wanted: Vec<(i32, i32)> = square(at, side).collect();
    let world = world(SEED);
    let counted = allocation_counter::measure(|| {
        Served::new(g, &world).serve(&wanted).unwrap();
    });
    let chunks = u64::try_from(side * side).unwrap();
    Cost {
        allocations: counted.count_total / chunks,
        bytes: counted.bytes_total / chunks,
    }
}

const SEED: i64 = 7;
/// Allocations and bytes for each chunk of a fresh area of 6 by 6 chunks.
const ALLOCATIONS: u64 = 35_200;
const BYTES: u64 = 29_300_000;

/// Work grows with the number of chunks and no faster, and a chunk stays within its budget of
/// allocations. The first chunk builds the worker's generator.
#[test]
fn the_work_of_a_chunk_stays_within_budget_and_grows_linearly() {
    let (g, ..) = setup_stem(Stem::OVERWORLD);
    serve_one(&g, &world(SEED), (1000, 1000));
    let small = cost(&g, 0, 3);
    let large = cost(&g, 100, 6);
    let report = format!("small {small:?}\nlarge {large:?}");
    assert!(large.allocations <= ALLOCATIONS, "allocations\n{report}");
    assert!(large.bytes <= BYTES, "bytes\n{report}");
    // Four times the area: each chunk costs no more, since the border is a smaller part.
    assert!(large.allocations <= small.allocations, "growth\n{report}");
}
