//! Water that vanilla moves after generation moves in a world of the plugin too.

use orewyn::test::prelude::*;

#[test]
fn water_flows_into_the_short_grass_beside_it() {
    Scenario::new()
        .plugin_under_test()
        .worlds(["a"])
        .generated_world("a", "fallow:world-gen", 424_242_424_242)
        .player("alice")
        .operator("alice", 2)
        // ponytail: 600 steps, so that the first chunks of a debug build are there.
        .at(600, "alice", Action::Command("tp -20 70 90".into()))
        .at(1100, "alice", Action::ObserveBlock(-21, 62, 90))
        .steps(1200)
        .assert(|view| {
            assert_eq!(view.blocks("alice"), ["-21,62,90 minecraft:water[level=0]"]);
        });
}
