//! What a generator builds once and what its chunks share.

use alloc::sync::Arc;
use core::sync::atomic::Ordering;

use super::TerrainGenerator;
use crate::blending::{self, Blender, OldTerrain};
use crate::fs::{Path, PathBuf};
use crate::stem::Stem;
use crate::terrain::Bound;
use crate::volume::Volume;
use orewyn::chunks::provider::OldChunks;
use orewyn::chunks::{BiomeRegistry, Preset};

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla/26.4.1")
}

fn generator() -> TerrainGenerator {
    TerrainGenerator::new(&data(), 1).expect("run `cargo xtask extract-data`")
}

/// A storage that may hold old chunks and holds none, as a server has for every overworld.
struct NoOldChunk;

impl OldChunks for NoOldChunk {
    fn may_hold_old_chunks(&self, _world: &str) -> bool {
        true
    }
}

fn served_generator() -> TerrainGenerator {
    let biomes = BiomeRegistry::new(Vec::new());
    let old = OldTerrain::new(Arc::new(NoOldChunk), "w".into(), &data(), biomes);
    let old = Some(Arc::new(old));
    TerrainGenerator::for_world(&data(), Stem::OVERWORLD, 1, &Preset::Normal, old)
        .expect("run `cargo xtask extract-data`")
}

#[test]
fn chunks_of_a_generator_share_one_material_system() {
    let generator = generator();
    let (first, _) = generator.env(0, 0);
    let (second, _) = generator.env(1, 0);
    assert!(Arc::ptr_eq(&first.system, &second.system));
}

#[test]
fn a_chunk_among_made_neighbours_samples_no_surface_level_again() {
    for generator in [generator(), served_generator()] {
        samples_little_among_neighbours(&generator);
    }
}

fn samples_little_among_neighbours(generator: &TerrainGenerator) {
    let computed = || {
        let kept = generator.surface_levels.as_ref().expect("shared");
        kept.computed.load(Ordering::Relaxed)
    };
    for (cx, cz) in (-1..=1).flat_map(|x| (-1..=1).map(move |z| (x, z))) {
        if (cx, cz) != (0, 0) {
            generator.generate(cx, cz).expect("neighbour");
        }
    }
    let before = computed();
    generator.generate(0, 0).expect("chunk");
    assert!(before > 0);
    assert!(computed() - before <= 4, "{}", computed() - before);
}

#[test]
fn kept_surface_levels_give_the_bits_of_a_fresh_sample() {
    let generator = generator();
    let surface = |cx: i32| Volume::new([16, 1, 16], [cx * 16, 0, -48]);
    // The second chunk reads two of its corners from the first.
    for cx in [-3, -2] {
        let got = generator.chunk_surface_levels(&surface(cx));
        let want = Bound::sample_volume(&generator.chunk_surface_level, &surface(cx));
        let bits = |v: &[f32]| v.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&got), bits(&want));
    }
}

#[test]
fn kept_point_values_give_the_bits_of_a_fresh_sample_and_are_computed_once() {
    let generator = generator();
    let level = &generator
        .aquifer_config
        .as_ref()
        .expect("aquifers")
        .surface_level;
    let kept = generator.surface_levels.as_ref().expect("shared");
    for _ in 0..2 {
        for (x, z) in [(0, 0), (-64, 128), (1024, -4)] {
            let got = kept.value(level, x, z);
            assert_eq!(got.to_bits(), level.sample_value(x, 0, z).to_bits());
        }
    }
    assert_eq!(kept.computed.load(Ordering::Relaxed), 3);
}

#[test]
fn a_chunk_that_blends_keeps_no_surface_level() {
    let generator = served_generator();
    let blender = Arc::new(Blender::empty());
    blending::with(Some(blender), || {
        assert!(generator.kept_levels().is_none());
    });
    assert!(generator.kept_levels().is_some());
}
