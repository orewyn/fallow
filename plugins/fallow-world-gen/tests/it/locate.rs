//! `/locate` of a world that the plugin generates answers as the vanilla server does.

use orewyn::test::prelude::*;

/// What vanilla 26.4.1 answers on the console for seed 4242: the structure, and the place and
/// distance, which the chat shows as a link.
const FOUND: [(&str, &str); 3] = [
    // A tag is named with the structure that was found.
    (
        "#minecraft:village (minecraft:village_taiga)",
        "[80, ~, -496] (502 blocks away)",
    ),
    ("minecraft:village_taiga", "[80, ~, -496] (502 blocks away)"),
    ("minecraft:mineshaft", "[-64, ~, -48] (80 blocks away)"),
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
        let structure = structure.split(' ').next().unwrap_or(structure);
        let line = format!("execute positioned 0 0 0 run locate structure {structure}");
        scenario = scenario.at(step, "alice", Action::Command(line));
    }
    scenario.steps(900).assert(|view| {
        let said = view.messages("alice").join("\n");
        for (structure, at) in FOUND {
            let found = said.lines().any(|line| {
                line.starts_with(&format!("The nearest {structure} is at ")) && line.ends_with(at)
            });
            assert!(found, "{structure} at {at}: {said}");
        }
    });
}
