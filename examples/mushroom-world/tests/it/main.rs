//! The example on a real instance.

use orewyn::test::prelude::*;

/// The step at which the chunks around the spawn point are there.
const LOADED: u64 = 600;

// ponytail: 600 steps, so that the first chunks of a debug build are there.
#[test]
fn the_ground_is_mycelium() {
    let columns = [(-17, -17), (-1, -1), (0, 0), (15, 15), (16, 16), (31, 30)];
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .worlds(["a"])
        .generated_world("a", "example:mushroom-world", 4242)
        .player("alice")
        .steps(LOADED + 2);
    for (x, z) in columns {
        for y in 40..128 {
            scenario = scenario.observe_block(LOADED, "alice", x, y, z);
        }
    }
    scenario.assert(|view| {
        let blocks = view.blocks("alice");
        assert!(
            blocks.iter().any(|b| b.contains("minecraft:mycelium")),
            "no mycelium: {blocks:?}"
        );
    });
}
