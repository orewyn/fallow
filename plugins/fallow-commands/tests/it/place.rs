//! `/place`.

use orewyn::test::prelude::*;

/// What alice was told, one message a line, without the escapes of [`crate::commands::said`].
fn told(view: &View) -> String {
    view.messages("alice").join("\n")
}

/// Runs each line as alice, twenty steps apart, and checks what she was told.
fn run(lines: &[&str], check: impl FnOnce(&str)) {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4);
    let mut step = 10;
    for line in lines {
        scenario = scenario.at(step, "alice", Action::Command((*line).into()));
        step += 20;
    }
    scenario.steps(step + 20).assert(|view| check(&told(view)));
}

#[test]
fn a_feature_is_placed_and_its_blocks_are_in_the_world() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4)
        .at(
            10,
            "alice",
            Action::Command("place feature end_platform 4 103 4".into()),
        );
    scenario = scenario.observe_block(60, "alice", 4, 102, 4);
    scenario.steps(80).assert(|view| {
        let said = told(view);
        assert!(
            said.contains("Placed \"minecraft:end_platform\" at 4, 103, 4"),
            "{said}"
        );
        let blocks = view.blocks("alice").join(";");
        assert!(blocks.contains("4,102,4 minecraft:obsidian"), "{blocks}");
    });
}

#[test]
fn a_template_a_structure_and_jigsaws_are_placed_with_vanillas_answers() {
    run(
        &[
            "place template minecraft:igloo/top 2 101 2",
            "clone 2 101 2 8 105 9 2 110 2 filtered minecraft:snow_block",
            "place template minecraft:igloo/top 18 101 2 clockwise_90 left_right 1 7 strict",
            "place structure igloo 4 101 20",
            "place jigsaw minecraft:village/plains/villagers minecraft:bottom 1 20 101 20",
        ],
        |said| {
            for answer in [
                "Loaded template \"minecraft:igloo/top\" at 2, 101, 2",
                "Successfully cloned",
                "Loaded template \"minecraft:igloo/top\" at 18, 101, 2",
                "Generated structure \"minecraft:igloo\" at 4, 101, 20",
                "Generated jigsaw at 20, 101, 20",
            ] {
                assert!(said.contains(answer), "{answer}: {said}");
            }
        },
    );
}

#[test]
fn what_is_not_there_is_refused_as_in_vanilla() {
    run(
        &[
            "place feature acme:nothing 4 101 4",
            "place template acme:nothing 4 101 4",
            "place jigsaw acme:nothing acme:nothing 1 4 101 4",
            "place feature end_platform 4000 101 4",
        ],
        |said| {
            for answer in [
                "There is no feature with type \"acme:nothing\"",
                "There is no template with ID \"acme:nothing\"",
                "Failed to generate jigsaw",
                "That position is not loaded",
            ] {
                assert!(said.contains(answer), "{answer}: {said}");
            }
        },
    );
}

#[test]
fn a_structure_that_a_structure_block_saved_wins_over_vanillas() {
    let lines = [
        "setblock 1 102 1 gold_block",
        "savingblock minecraft:igloo/top 1 101 1",
        "setblock 2 101 1 redstone_block",
        "place template minecraft:igloo/top 6 101 6",
    ];
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .sibling("fallow-example-structure-block")
        .arena()
        .player("alice")
        .operator("alice", 4);
    let mut step = 10;
    for line in lines {
        scenario = scenario.at(step, "alice", Action::Command(line.into()));
        step += 20;
    }
    scenario = scenario.observe_block(step, "alice", 6, 101, 6);
    scenario.steps(step + 20).assert(|view| {
        let blocks = view.blocks("alice").join(";");
        assert!(
            blocks.contains("6,101,6 minecraft:gold_block"),
            "{blocks}: {}",
            told(view)
        );
    });
}
