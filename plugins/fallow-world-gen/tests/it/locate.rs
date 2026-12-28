//! `/locate` of a world that the plugin generates answers as the vanilla server does.

use orewyn::test::prelude::*;

/// What vanilla 26.4.1 answers on the console for seed 4242.
const FOUND: [(&str, &str); 2] = [
    (
        "#minecraft:village",
        "The nearest #minecraft:village (minecraft:village_taiga) is at [80, ~, -496] (502 blocks away)",
    ),
    (
        "minecraft:mineshaft",
        "The nearest minecraft:mineshaft is at [-64, ~, -48] (80 blocks away)",
    ),
];

#[test]
fn locate_finds_the_structures_that_vanilla_finds() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .worlds(["a"])
        .generated_world("a", "fallow:world-gen", 4242)
        .player("alice")
        .operator("alice", 2);
    // ponytail: 600 steps, so that the first chunks of a debug build are there.
    for (step, (structure, _)) in (600..).step_by(100).zip(FOUND) {
        let line = format!("execute positioned 0 0 0 run locate structure {structure}");
        scenario = scenario.at(step, "alice", Action::Command(line));
    }
    scenario.steps(900).assert(|view| {
        let said = view.messages("alice").join("\n");
        for (_, answer) in FOUND {
            assert!(said.contains(answer), "{answer}: {said}");
        }
    });
}
