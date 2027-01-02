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

#[test]
fn a_pulse_sounds_a_note_block_and_a_bell_and_primes_tnt_once() {
    let blocks = [
        "1 64 0 minecraft:note_block",
        "3 64 0 minecraft:bell[attachment=floor]",
        "5 64 0 minecraft:tnt",
    ];
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        // So that only the plugin runs circuits.
        .without("vanilla:redstone")
        .player("alice")
        .at(1, "alice", Action::MoveTo(3.5, 64.0, 3.5));
    for (step, block) in (BUILD..).step_by(5).zip(blocks) {
        scenario = scenario.console(step, &format!("setblock {block}"));
    }
    for (step, x) in (PULL..).step_by(5).zip([1, 3, 5]) {
        scenario = scenario.console(step, &format!("setblock {x} 64 1 minecraft:redstone_block"));
    }
    scenario
        .observe_block(LOOK, "alice", 5, 64, 0)
        .steps(LOOK + 2)
        .assert(|view| {
            let heard = |kind: &str, part: &str| {
                let log = view.log().of_kind(kind);
                log.iter().filter(|seen| seen.value.contains(part)).count()
            };
            let all: Vec<&str> = view
                .log()
                .of_kind("sound")
                .iter()
                .map(|s| &*s.value)
                .collect();
            assert_eq!(
                heard("sound", "block.note_block.basedrum Record"),
                1,
                "{all:?}"
            );
            assert_eq!(heard("sound", "block.bell.use Block"), 1, "{all:?}");
            assert_eq!(heard("sound", "entity.tnt.primed Block"), 1, "{all:?}");
            assert_eq!(heard("block-event", "0 0 at 1,64,0"), 1);
            assert_eq!(heard("block-event", "at 3,64,0"), 1);
            let seen = view.blocks("alice");
            assert_eq!(seen, ["5,64,0 minecraft:air"]);
        });
}
