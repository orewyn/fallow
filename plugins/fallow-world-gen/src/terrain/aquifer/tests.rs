//! The answer that needs no distances is the one that the distances give.

use super::Aquifer;
use crate::fs::Path;
use crate::terrain::Cell;
use crate::terrain::generator::TerrainGenerator;
use crate::volume::Volume;

#[test]
fn a_settled_gap_is_what_the_nearest_centres_decide() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla/26.4.1");
    let generator = TerrainGenerator::new(&dir, 1).expect("run `cargo xtask extract-data`");
    let (mut settled, mut open) = (0, 0);
    for (cx, cz) in [(0, 0), (37, -12), (-300, 500), (1000, 1000)] {
        let volume = Volume::new([16, 384, 16], [cx * 16, -64, cz * 16]);
        let Aquifer::Noise(mut aquifer) = generator.aquifer(&volume) else {
            panic!("the overworld has aquifers");
        };
        let blocks = (0..16).flat_map(|x| (0..16).map(move |z| (cx * 16 + x, cz * 16 + z)));
        for ((bx, bz), by) in blocks.flat_map(|at| (-64..64).map(move |y| (at, y))) {
            let Some(fluid) = aquifer.settled(bx, by, bz) else {
                open += 1;
                continue;
            };
            let (d, centres) = aquifer.nearest(bx, by, bz);
            for density in [0.0, -0.01, -1.0] {
                let cell = aquifer.decide(bx, by, bz, density, &d, &centres);
                assert_eq!(cell, Cell::Block(fluid), "{bx} {by} {bz}");
                assert!(!aquifer.should_schedule_fluid_update(), "{bx} {by} {bz}");
            }
            settled += 1;
        }
    }
    // Both ways are taken often, so the comparison says something.
    assert!(
        settled * 4 > open && open > 1000,
        "{settled} settled, {open} not"
    );
}
