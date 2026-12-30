//! What a player sees: using the magma block sets the air above the planks beside it alight.

use orewyn::test::prelude::*;

/// The first use only reads the data, and a use may throw its sparks wide.
const USES: u64 = 40;

#[test]
fn using_magma_lights_a_fire_near_it() {
    // Planks on each side, on the level of the magma.
    let planks = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "tp alice 0.5 64 -2.5")
        .console(1, "setblock 0 64 0 minecraft:magma_block");
    for (x, z) in planks {
        scenario = scenario.console(1, &format!("setblock {x} 64 {z} minecraft:oak_planks"));
    }
    for n in 0..USES {
        let step = 5 + n * 3;
        scenario = scenario.at(step, "alice", Action::Use(0, 64, 0, Face::Up));
        // A flame may burn out before the last use, so each use is looked at.
        for (x, z) in planks {
            scenario = scenario.observe_block(step + 2, "alice", x, 65, z);
        }
    }
    scenario.steps(5 + USES * 3).assert(|view| {
        let seen = view.blocks("alice");
        let lit = seen.iter().any(|b| b.contains("minecraft:fire"));
        assert!(lit, "{seen:?}");
    });
}
