//! A plot reads only what a placement asks for, and places what a full copy would.

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a test fails by panicking"
)]

use std::cell::Cell;
use std::sync::Arc;

use fallow_world_gen::biome::ChunkBiomes;
use fallow_world_gen::features::feature::Ctx;
use fallow_world_gen::features::plot::Plot;
use fallow_world_gen::features::{ChunkData, Heightmap, Library, Region, library_of};
use fallow_world_gen::fs::Path;
use fallow_world_gen::random::WorldgenRandom;
use fallow_world_gen::state::Anchors;
use orewyn::chunks::behaviour::{BlockView, Pos};
use orewyn::chunks::{ChunkPos, Dimension};

const BOTTOM: i32 = 84;
const HEIGHT: i32 = 64;
const ORIGIN: Pos = [4, 101, 4];

/// Dirt up to 99, grass blocks at 100, air above, and stone at `stone`. It counts its reads.
struct Ground {
    dirt: u32,
    grass: u32,
    stone: u32,
    at: Vec<Pos>,
    reads: Cell<usize>,
}

impl BlockView for Ground {
    fn state(&self, pos: Pos) -> Option<u32> {
        self.reads.set(self.reads.get() + 1);
        Some(match pos[1] {
            _ if self.at.contains(&pos) => self.stone,
            ..100 => self.dirt,
            100 => self.grass,
            _ => 0,
        })
    }
}

fn library() -> Arc<Library> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/vanilla/26.4.1");
    library_of(&Path::from(dir)).expect("no data/vanilla: run `cargo xtask extract-data`")
}

fn ground(library: &Library, stone: &[Pos]) -> Ground {
    let of = |name| library.shared.registry.default_state(name).unwrap();
    Ground {
        dirt: of("minecraft:dirt"),
        grass: of("minecraft:grass_block"),
        stone: of("minecraft:stone"),
        at: stone.to_vec(),
        reads: Cell::new(0),
    }
}

fn chunks() -> impl Iterator<Item = ChunkPos> {
    (-1..=1).flat_map(|x| (-1..=1).map(move |z| ChunkPos { x, z }))
}

/// What the configured feature `name` changes, placed into a copy of every block.
fn on_copy(library: &Library, world: &Ground, name: &str, seed: i64) -> Vec<(Pos, u32)> {
    let extent = Dimension {
        min_y: BOTTOM,
        height: HEIGHT,
        sky_light: true,
    };
    let anchors = Anchors {
        min_y: BOTTOM,
        height: HEIGHT,
        sea_level: 63,
    };
    let mut region = Region::new(Arc::clone(&library.shared), 0, extent, anchors);
    let positions = |at: ChunkPos| {
        (BOTTOM..BOTTOM + HEIGHT).flat_map(move |y| {
            (0..16).flat_map(move |z| (0..16).map(move |x| [at.x * 16 + x, y, at.z * 16 + z]))
        })
    };
    for at in chunks() {
        let states = positions(at).map(|p| u16::try_from(world.state(p).unwrap()).unwrap());
        let biomes = ChunkBiomes::new((at.x, at.z), (BOTTOM, HEIGHT), 0, |_, _, _| {
            Arc::from("minecraft:plains")
        });
        region.insert(
            (at.x, at.z),
            ChunkData::new(states.collect(), Arc::new(biomes)),
        );
    }
    place(library, &mut region, name, seed);
    let mut changed: Vec<_> = chunks()
        .flat_map(positions)
        .filter_map(|p| {
            let new = region.get(p[0], p[1], p[2]);
            (new != world.state(p).unwrap()).then_some((p, new))
        })
        .collect();
    changed.sort_unstable();
    changed
}

fn place(library: &Library, region: &mut Region, name: &str, seed: i64) -> bool {
    let name = serde_json::Value::from(name);
    let feature = library.configured_from(&name).unwrap();
    let mut random = WorldgenRandom::new(seed);
    let mut ctx = Ctx {
        region,
        random: &mut random,
        lib: library,
    };
    feature.place(&mut ctx, ORIGIN)
}

#[test]
fn a_plot_places_the_same_blocks_as_a_copy_and_reads_few() {
    let library = library();
    let stones: [&[Pos]; 3] = [&[], &[[4, 103, 4]], &[[6, 105, 4], [3, 106, 5]]];
    let features = [
        "minecraft:oak",
        "minecraft:fancy_oak",
        "minecraft:mega_spruce",
        "minecraft:dark_oak",
        "minecraft:cherry",
        "minecraft:mangrove",
        "minecraft:flower_default",
    ];
    for name in features {
        for (seed, stone) in (0..8).flat_map(|seed| stones.map(|stone| (seed, stone))) {
            let world = ground(&library, stone);
            let around = (ChunkPos { x: 0, z: 0 }, chunks());
            let mut plot = Plot::new(&world, &library, (BOTTOM, HEIGHT), around);
            plot.place(|region| place(&library, region, name, seed));
            let (mut changed, lost) = plot.changes();
            changed.sort_unstable();
            let reads = world.reads.get();
            assert!(!lost);
            assert_eq!(
                changed,
                on_copy(&library, &world, name, seed),
                "{name} {seed}"
            );
            assert!(reads < 16_000, "{name} {seed}: {reads} reads");
        }
    }
}

#[test]
fn a_plot_finds_the_heights_that_a_copy_finds() {
    let library = library();
    let world = ground(&library, &[[4, 120, 4]]);
    let around = (ChunkPos { x: 0, z: 0 }, chunks());
    let mut plot = Plot::new(&world, &library, (BOTTOM, HEIGHT), around);
    let stone = world.stone;
    let heights = plot.place(|region| {
        let before = region.height(Heightmap::WorldSurface, 4, 4);
        region.set(4, 130, 4, stone);
        let of = [Heightmap::WorldSurface, Heightmap::WorldSurfaceWg];
        (before, of.map(|map| region.height(map, 4, 4)))
    });
    assert_eq!(heights, (121, [131, 121]));
}
