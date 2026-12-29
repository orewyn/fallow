//! The fluids that vanilla ticks when a chunk becomes full, which the served chunk asks the
//! running world to tick.

use super::{serve_one, setup, world};

#[test]
fn water_that_vanilla_moves_after_generation_waits_for_a_tick() {
    let (g, _, _) = setup();
    let chunk = serve_one(&g, &world(424_242_424_242, true), (-2, 5));
    // Vanilla ticks these as the chunk becomes full: the water then turns the short grass at
    // -21 62 90 into a source and flows east of the next three.
    for [x, y, z] in [[-22, 62, 90], [-21, 62, 91], [-21, 62, 92], [-21, 62, 93]] {
        let ticks = chunk.ticks.fluids.iter();
        let found = ticks
            .filter(|t| (t.pos.x, t.pos.y, t.pos.z) == (x, y, z))
            .collect::<Vec<_>>();
        assert_eq!(found.len(), 1, "one tick at {x} {y} {z}");
        assert_eq!(
            (found[0].name.as_str(), found[0].delay),
            ("minecraft:water", 0)
        );
    }
}
