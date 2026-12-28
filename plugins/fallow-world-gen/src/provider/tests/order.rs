//! What a served chunk depends on: the order of the decorations around it, and nothing else.

#![allow(clippy::disallowed_types, reason = "a test measures time")]

use orewyn::chunks::codec::encode_chunk;
use orewyn::chunks::provider::WorldCtx;

use super::super::Served;
use super::{serve_one, setup};
use crate::features::FeatureWorld;

/// A forest, with trees that reach across chunk borders.
const SEED: i64 = 12345;
const CHUNKS: [(i32, i32); 3] = [(5, -3), (6, -3), (5, -2)];

fn world(structures: bool) -> WorldCtx {
    WorldCtx {
        world: "minecraft:overworld".into(),
        seed: SEED,
        structures,
        dimension: "minecraft:overworld".into(),
        preset: orewyn::chunks::Preset::Normal,
    }
}

/// A chunk asked for alone takes the decorations of the 9 chunks around it, in tiles, as a
/// world that decorates them one at a time in memory does.
#[test]
fn a_lone_chunk_is_that_of_one_world_decorated_in_order() {
    let (g, ..) = setup();
    let dir = crate::fs::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla/26.4.1");
    for (cx, cz) in CHUNKS {
        let mut whole = FeatureWorld::new(&dir, SEED).unwrap();
        whole.generate(cx, cz).unwrap();
        let chunk = serve_one(&g, &world(false), (cx, cz));
        let differ = (-64..320)
            .flat_map(|y| (0..256).map(move |i| (cx * 16 + i % 16, y, cz * 16 + i / 16)))
            .filter(|(x, y, z)| chunk.block(*x, *y, *z) != Some(whole.state(*x, *y, *z)))
            .count();
        assert_eq!(differ, 0, "blocks of chunk {cx} {cz}");
    }
}

#[test]
fn the_same_request_gives_the_same_chunks_on_any_generator() {
    let (first, ..) = setup();
    let (second, ..) = setup();
    let serve = |g| -> Vec<Vec<u8>> {
        let world = world(true);
        let chunks = Served::new(g, &world).serve(&CHUNKS).unwrap();
        chunks.iter().map(encode_chunk).collect()
    };
    serve_one(&second, &world(true), (100, 100));
    assert_eq!(serve(&first), serve(&second));
}

/// A restart, or a world that another generator of the same blocks made, leaves no seam: what
/// an unfinished chunk carries is saved with it.
#[test]
fn a_saved_world_goes_on_as_if_it_never_stopped() {
    let world = world(true);
    let (first, ..) = setup();
    let (second, ..) = setup();
    let next = [(7, -3), (7, -2), (8, -3)];
    let mut whole = Served::new(&first, &world);
    whole.serve(&CHUNKS).unwrap();
    let saved = whole.save();
    let want = whole.serve(&next).unwrap();
    let mut resumed = Served::new(&second, &world);
    resumed.load(&saved);
    let got = resumed.serve(&next).unwrap();
    for (got, want) in got.iter().zip(&want) {
        assert_eq!(
            encode_chunk(got),
            encode_chunk(want),
            "chunk {:?}",
            want.pos
        );
    }
}

/// What an area of decorated chunks costs for each chunk, on one worker and on all cores:
/// `cargo test --release -p orewyn-vanilla features_cost -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn features_cost() {
    const SIDE: i32 = 16;
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    for workers in [1, cores] {
        let (g, ..) = setup();
        // The first chunk builds the worker's generator, and needs the most decorations.
        let started = std::time::Instant::now();
        serve_one(&g, &world(false), (0, 0));
        let first = started.elapsed();
        let started = std::time::Instant::now();
        std::thread::scope(|scope| {
            for w in 0..workers {
                let g = &g;
                scope.spawn(move || {
                    let all = (0..SIDE).flat_map(|x| (0..SIDE).map(move |z| (x, z)));
                    for pos in all.skip(w).step_by(workers) {
                        serve_one(g, &world(false), pos);
                    }
                });
            }
        });
        let chunks = u32::try_from(SIDE * SIDE).unwrap();
        eprintln!(
            "{workers} workers: first chunk {first:?}; {SIDE} by {SIDE} chunks asked alone: \
             {:?} of wall time for each",
            started.elapsed() / chunks,
        );
    }
}
