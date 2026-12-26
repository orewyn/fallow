//! What a player sees: fire lights an obsidian frame by the rules of the plugin, and the portal
//! goes out when a part of the frame goes.

use orewyn::test::prelude::*;

const LOOK: u64 = 40;
const BROKEN: u64 = 60;

#[test]
fn fire_lights_a_frame_that_must_stay_whole() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "fill 1 63 2 4 67 2 minecraft:obsidian")
        .console(2, "fill 2 64 2 3 66 2 minecraft:air")
        .console(10, "setblock 2 64 2 minecraft:fire");
    scenario = scenario
        .observe_block(LOOK, "alice", 3, 66, 2)
        .console(LOOK + 5, "setblock 1 65 2 minecraft:air")
        .observe_block(BROKEN, "alice", 3, 66, 2);
    scenario.steps(BROKEN + 2).assert(|view| {
        let seen = view.blocks("alice");
        assert!(seen[0].contains("nether_portal"), "{seen:?}");
        assert!(seen[1].contains("air"), "{seen:?}");
    });
}
