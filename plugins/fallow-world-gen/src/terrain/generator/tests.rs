//! What a generator builds once and what its chunks share.

use alloc::sync::Arc;
use core::sync::atomic::Ordering;

use super::TerrainGenerator;
use crate::fs::Path;
use crate::terrain::Bound;
use crate::volume::Volume;

fn generator() -> TerrainGenerator {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla/26.4.1");
    TerrainGenerator::new(&dir, 1).expect("run `cargo xtask extract-data`")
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
    let generator = generator();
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
