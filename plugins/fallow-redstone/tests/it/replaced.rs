//! A block placed where another one was broken before its scheduled tick.

use orewyn::test::prelude::*;

const BUILD: u64 = 5;
const FIRST: u64 = 20;
const AGAIN: u64 = 40;
const LOOK: u64 = 60;

#[test]
fn an_observer_placed_where_one_was_broken_before_its_pulse_still_pulses() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .at(1, "alice", Action::MoveTo(1.5, 64.0, 2.5))
        // The bulb turns on at a pulse and stays on.
        .console(BUILD, "setblock 1 64 0 minecraft:copper_bulb")
        .console(BUILD + 5, "setblock 2 64 0 minecraft:observer[facing=east]")
        .console(FIRST, "setblock 3 64 0 minecraft:stone")
        // The same step, so the pulse has not come yet.
        .console(FIRST, "setblock 2 64 0 minecraft:air")
        .console(AGAIN - 5, "setblock 2 64 0 minecraft:observer[facing=east]")
        .observe_block(AGAIN - 1, "alice", 1, 64, 0)
        .console(AGAIN, "setblock 3 64 0 minecraft:air")
        .observe_block(LOOK, "alice", 1, 64, 0)
        .steps(LOOK + 2)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen[0].contains("lit=false"), "{seen:?}");
            assert!(seen[1].contains("lit=true"), "{seen:?}");
        });
}
