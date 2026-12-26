//! Guards against slowdowns and changed output, by counting and hashing and never by timing.
//! Unlike the other provider tests, these fail without `data/vanilla`: they never skip.
//!
//! A budget only goes down. When generation gets cheaper, set it a tenth above the new counts,
//! which a failing assert prints.

use alloc::sync::Arc;
use core::fmt::Write as _;

use orewyn::chunks::provider::{WorldCtx, WorldGenerator};
use orewyn::chunks::{BiomeRegistry, BlockRegistry, Chunk, Dimension, Preset, Status};
use sha2::{Digest, Sha256};

use super::super::VanillaGenerator;
use super::{empty_in, setup_stem};
use crate::stem::Stem;

type Setup = (VanillaGenerator, Arc<BlockRegistry>, BiomeRegistry);

fn required(stem: Stem) -> Setup {
    setup_stem(stem).expect("no data/vanilla: run `cargo xtask check --changed`, which gets it")
}

fn world(seed: i64) -> WorldCtx {
    WorldCtx {
        world: "minecraft:overworld".into(),
        seed,
        structures: true,
        dimension: "minecraft:overworld".into(),
        preset: Preset::Normal,
    }
}

fn serve((g, blocks, biomes): &Setup, dimension: Dimension, seed: i64, at: (i32, i32)) -> Chunk {
    let chunk = empty_in(dimension, blocks, biomes, at.0, at.1);
    g.generate(&world(seed), chunk, Status::Features, &[])
        .unwrap()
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

fn fingerprint(stem: Stem, dimension: Dimension, chunks: &[(i64, i32, i32)]) -> String {
    let setup = required(stem);
    let mut hash = Sha256::new();
    for &(seed, x, z) in chunks {
        hash_into(&mut hash, &serve(&setup, dimension, seed, (x, z)));
    }
    let mut hex = String::new();
    for byte in hash.finalize() {
        write!(hex, "{byte:02x}").unwrap();
    }
    hex
}

/// The outcome of generation stays the same. A change of these values is a change of the
/// world: only a fix towards vanilla, proven by the reference tests, may make one.
#[test]
fn generated_chunks_are_those_of_the_fingerprint() {
    let got = [
        fingerprint(
            Stem::OVERWORLD,
            Dimension::OVERWORLD,
            &[
                (1, 0, 0),
                (1, 3, -2),
                (1, 40, 17),
                (1, -700, 900),
                (12345, 5, -3),
            ],
        ),
        fingerprint(Stem::NETHER, Dimension::NETHER, &[(1, 0, 0), (1, -9, 31)]),
        fingerprint(Stem::END, Dimension::END, &[(1, 0, 0), (1, 80, -75)]),
    ];
    assert_eq!(
        got,
        [
            "6aca80efe7f829430daa40feb1a6cca74b627c6a57e129302f8a482c90a2bd43",
            "a2920815e8e70b36b4a593ed3a37d40cb195e0ca11390ee90f9bfbfb69ca07cf",
            "d565cc7c2df858924e8e71ee006e80e669189160fe5c654e363df95ac7009270",
        ]
    );
}

/// The square of `side` chunks that starts at `(at, at)`.
fn square(at: i32, side: i32) -> impl Iterator<Item = (i32, i32)> {
    (at..at + side).flat_map(move |x| (at..at + side).map(move |z| (x, z)))
}

/// What serving a square cost: allocations, bytes and decorations, each for one chunk.
#[derive(Debug)]
struct Cost {
    allocations: u64,
    bytes: u64,
    decorations: u64,
    terrains: u64,
}

fn cost(setup: &Setup, at: i32, side: i32) -> Cost {
    let made = || (setup.0.decorations.made(), setup.0.terrain.made());
    let before = made();
    let counted = allocation_counter::measure(|| {
        for pos in square(at, side) {
            serve(setup, Dimension::OVERWORLD, SEED, pos);
        }
    });
    let chunks = u64::try_from(side * side).unwrap();
    Cost {
        allocations: counted.count_total / chunks,
        bytes: counted.bytes_total / chunks,
        decorations: made().0 - before.0,
        terrains: made().1 - before.1,
    }
}

const SEED: i64 = 7;
/// Where the fresh areas of 6 by 6 chunks start. A structure is laid out once, by whichever
/// area reaches it first, so one area alone measures mostly where its structures are.
const AREAS: [i32; 4] = [100, 200, 300, 400];
/// Allocations and bytes for each chunk of those areas, on average.
const ALLOCATIONS: u64 = 18_300;
const BYTES: u64 = 18_800_000;
/// Allocations for a chunk whose terrain and decorations are kept.
const KEPT_ALLOCATIONS: u64 = 260;

/// The mean cost of the [`AREAS`].
fn mean_of_areas(setup: &Setup) -> Cost {
    let costs = AREAS.map(|at| cost(setup, at, 6));
    let mean = |of: fn(&Cost) -> u64| costs.iter().map(of).sum::<u64>() / 4;
    Cost {
        allocations: mean(|c| c.allocations),
        bytes: mean(|c| c.bytes),
        decorations: mean(|c| c.decorations),
        terrains: mean(|c| c.terrains),
    }
}

/// Work grows with the number of chunks and no faster, nothing is made twice, and a chunk
/// stays within its budget of allocations. The first chunk builds the worker's generator.
#[test]
fn the_work_of_a_chunk_stays_within_budget_and_grows_linearly() {
    let setup = required(Stem::OVERWORLD);
    serve(&setup, Dimension::OVERWORLD, SEED, (1000, 1000));
    let small = cost(&setup, 0, 3);
    let large = mean_of_areas(&setup);
    let again = cost(&setup, 100, 6);
    let report = format!("small {small:?}\nlarge {large:?}\nagain {again:?}");
    assert!(large.allocations <= ALLOCATIONS, "allocations\n{report}");
    assert!(large.bytes <= BYTES, "bytes\n{report}");
    assert!(again.allocations <= KEPT_ALLOCATIONS, "kept\n{report}");
    assert_eq!((again.decorations, again.terrains), (0, 0), "{report}");
    // Four times the area: each chunk costs no more, since the border is a smaller part.
    assert!(large.allocations <= small.allocations, "growth\n{report}");
    assert!(
        large.decorations <= 4 * small.decorations,
        "growth\n{report}"
    );
    assert!(large.terrains <= 4 * small.terrains, "growth\n{report}");
}
