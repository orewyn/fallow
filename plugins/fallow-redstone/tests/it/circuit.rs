//! What a player sees: a lever powers dust, a repeater and a lamp, by the rules of the plugin.

use orewyn::test::prelude::*;

const BUILD: u64 = 5;
const PULL: u64 = 60;
const LOOK: u64 = 100;

#[test]
fn a_lever_lights_a_lamp_through_dust_and_a_repeater() {
    let blocks = [
        "1 64 0 minecraft:lever[face=floor,facing=east]",
        "2 64 0 minecraft:redstone_wire",
        "3 64 0 minecraft:redstone_wire",
        "4 64 0 minecraft:repeater[facing=west]",
        "5 64 0 minecraft:redstone_lamp",
    ];
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .at(1, "alice", Action::MoveTo(1.5, 64.0, 2.5));
    for (step, block) in (BUILD..).step_by(5).zip(blocks) {
        scenario = scenario.console(step, &format!("setblock {block}"));
    }
    scenario
        .observe_block(PULL - 1, "alice", 5, 64, 0)
        .at(PULL, "alice", Action::Use(1, 64, 0, Face::Up))
        .observe_block(LOOK, "alice", 5, 64, 0)
        .steps(LOOK + 2)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen[0].contains("lit=false"), "{seen:?}");
            assert!(seen[1].contains("lit=true"), "{seen:?}");
        });
}

#[test]
fn a_piston_hears_dust_that_a_lever_powers_and_unpowers() {
    let blocks = [
        "1 64 0 minecraft:lever[face=floor,facing=east]",
        "2 64 0 minecraft:redstone_wire",
        "3 64 0 minecraft:redstone_wire",
        "4 64 0 minecraft:piston[facing=up]",
    ];
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .at(1, "alice", Action::MoveTo(1.5, 64.0, 2.5));
    for (step, block) in (BUILD..).step_by(5).zip(blocks) {
        scenario = scenario.console(step, &format!("setblock {block}"));
    }
    scenario
        .at(PULL, "alice", Action::Use(1, 64, 0, Face::Up))
        .observe_block(LOOK, "alice", 4, 64, 0)
        .at(LOOK + 5, "alice", Action::Use(1, 64, 0, Face::Up))
        .observe_block(LOOK + 45, "alice", 4, 64, 0)
        .steps(LOOK + 47)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen[0].contains("extended=true"), "{seen:?}");
            assert!(seen[1].contains("extended=false"), "{seen:?}");
        });
}
