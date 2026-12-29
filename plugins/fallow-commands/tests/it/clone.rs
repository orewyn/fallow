//! `/clone`.

use orewyn::test::prelude::*;

use crate::commands::{alice, assert_said, said, typed};

/// Runs each line as alice, five steps apart, and gives the scenario and the next step.
fn run(lines: &[&str]) -> (Scenario, u64) {
    // `orewyn:overworld` and `orewyn:nether`; nobody is in the second.
    let scenario = alice().worlds(["overworld", "nether"]);
    let count = u64::try_from(lines.len()).unwrap_or(0);
    (typed(scenario, 5, lines), 10 + count * 5)
}

/// Looks at each position after the lines ran.
fn blocks_after(lines: &[&str], at: &[[i32; 3]], check: impl FnOnce(&str, Vec<&str>)) {
    let (mut scenario, step) = run(lines);
    for &[x, y, z] in at {
        scenario = scenario.observe_block(step + 10, "alice", x, y, z);
    }
    scenario
        .steps(step + 20)
        .assert(|view| check(&said(view, "alice"), view.blocks("alice")));
}

#[test]
fn a_box_is_cloned_with_its_states_and_a_masked_clone_leaves_air_out() {
    blocks_after(
        &[
            "setblock 1 101 1 oak_log[axis=x]",
            "setblock 4 101 2 stone",
            "clone 1 101 1 2 101 2 4 101 1 masked",
        ],
        &[[4, 101, 1], [4, 101, 2]],
        |said, blocks| {
            assert!(said.contains("Successfully cloned 1 block(s)"), "{said}");
            let blocks = blocks.join(";");
            assert!(blocks.contains("oak_log[axis=x]"), "{blocks}");
            assert!(blocks.contains("4,101,2 minecraft:stone"), "{blocks}");
        },
    );
}

#[test]
fn a_move_takes_the_source_away_and_a_filter_picks_the_blocks() {
    blocks_after(
        &[
            "setblock 1 101 1 stone",
            "setblock 2 101 1 oak_planks",
            "setblock 1 102 1 torch",
            "clone 1 101 1 2 102 1 4 101 1 move",
            "clone from orewyn:overworld 4 101 1 5 101 1 to orewyn:overworld 7 101 1 strict filtered #minecraft:planks force",
        ],
        &[
            [1, 101, 1],
            [1, 102, 1],
            [4, 101, 1],
            [4, 102, 1],
            [7, 101, 1],
            [8, 101, 1],
        ],
        |said, blocks| {
            assert_said(
                said,
                &[
                    "Successfully cloned 4 block(s)",
                    "Successfully cloned 1 block(s)",
                ],
            );
            let blocks = blocks.join(";");
            assert_said(
                &blocks,
                &[
                    "1,101,1 minecraft:air",
                    "1,102,1 minecraft:air",
                    "4,101,1 minecraft:stone",
                    "4,102,1 minecraft:torch",
                    "7,101,1 minecraft:air",
                    "8,101,1 minecraft:oak_planks",
                ],
            );
        },
    );
}

#[test]
fn a_chest_keeps_its_items_when_it_is_moved_from_the_console() {
    let scenario = alice()
        .at(
            10,
            "alice",
            Action::Command("setblock 1 101 2 chest".into()),
        )
        .at(15, "alice", Action::Command("give alice diamond 3".into()))
        .at(20, "alice", Action::Use(1, 101, 2, Face::Up))
        // The hotbar of a chest's menu starts at slot 54.
        .at(25, "alice", Action::ClickMenu(54))
        .at(30, "alice", Action::ClickMenu(0))
        .at(35, "alice", Action::CloseMenu)
        .console(40, "clone 1 101 2 1 101 2 3 101 2 move")
        .at(50, "alice", Action::Use(3, 101, 2, Face::Up))
        .at(55, "alice", Action::ClickMenu(0))
        .at(60, "alice", Action::ClickMenu(54))
        .at(65, "alice", Action::CloseMenu)
        .at(70, "alice", Action::Command("clear alice diamond 0".into()));
    scenario.steps(80).assert(|view| {
        let said = said(view, "alice");
        let message = "Found 3 matching item(s) on player alice";
        assert!(said.contains(message), "{said}");
    });
}

#[test]
fn a_clone_that_cannot_be_done_says_why() {
    let (scenario, step) = run(&[
        "setblock 1 101 1 stone",
        "clone 1 101 1 2 101 1 2 101 1",
        "clone 1 101 1 1 101 1 3 101 1 filtered dirt",
        "clone 1 101 1 1 101 1 3 101 1 sideways",
        "clone 1 101 1 1 101 1 9000 101 9000",
        "clone from nowhere 1 101 1 1 101 1 3 101 1",
        "clone 1 101 1 1 101 1 to orewyn:nether 1 101 1",
        "gamerule max_block_modifications 1",
        "clone 1 101 1 2 101 1 1 103 1",
    ]);
    scenario.steps(step + 10).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "The source and destination areas cannot overlap",
                "No blocks were cloned",
                "Incorrect argument for command",
                "That position is not loaded",
                "Unknown dimension 'nowhere'",
                "Too many blocks in the specified area (maximum 1, but specified 2)",
            ],
        );
    });
}

#[test]
fn two_large_clones_in_one_tick_lose_nothing() {
    let mut scenario = alice()
        .console(10, "fill 0 101 0 39 110 24 stone")
        // Slabs are no full cube, so a move clears them before it writes.
        .console(15, "fill 0 121 0 39 130 29 oak_slab")
        // 10000 writes, and then 12000 clears and 12000 writes, in the same tick.
        .observe_block(23, "alice", 1, 101, 2)
        .console(25, "clone 0 101 0 39 110 24 0 141 0")
        .observe_block(23, "alice", 1, 101, 2)
        .console(25, "clone 0 121 0 39 130 29 0 161 0 move");
    scenario = scenario
        .observe_block(45, "alice", 0, 121, 0)
        .observe_block(45, "alice", 39, 170, 29);
    scenario.steps(55).assert(|view| {
        let blocks = view.blocks("alice").join(";");
        assert_said(
            &blocks,
            &["0,121,0 minecraft:air", "39,170,29 minecraft:oak_slab"],
        );
    });
}

/// A button that was pressed waits for the tick that releases it. `fallow:redstone` presses
/// and releases it. A step is 3 ticks, so the source is released 10 steps after the press.
#[test]
fn a_clone_copies_the_block_ticks_that_wait() {
    let button = "oak_button[face=floor,facing=north,powered=false]";
    Scenario::new()
        .plugin_under_test()
        .sibling("fallow-redstone")
        .arena()
        .player("alice")
        .at(1, "alice", Action::MoveTo(1.5, 64.0, 2.5))
        .console(5, &format!("setblock 1 64 0 {button}"))
        .at(20, "alice", Action::Use(1, 64, 0, Face::Up))
        .console(25, "clone 1 64 0 1 64 0 3 64 0 strict")
        .observe_block(27, "alice", 3, 64, 0)
        .observe_block(40, "alice", 3, 64, 0)
        .steps(42)
        .assert(|view| {
            let blocks = view.blocks("alice");
            let [pressed, released] = blocks[..] else {
                panic!("two looks at the copy: {blocks:?}");
            };
            assert!(pressed.contains("powered=true"), "{pressed}");
            assert!(released.contains("powered=false"), "{released}");
        });
}
