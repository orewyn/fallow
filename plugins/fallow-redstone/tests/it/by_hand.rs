//! What a block takes from its surroundings when a player places it, and not when a command
//! sets it.

use orewyn::test::prelude::*;

const BUILD: u64 = 5;
const PLACE: u64 = 20;
const LOOK: u64 = 60;

#[test]
fn a_lamp_placed_by_hand_next_to_power_is_lit_and_a_set_one_is_not() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .at(1, "alice", Action::MoveTo(1.5, 64.0, 2.5))
        .console(BUILD, "setblock 0 64 0 minecraft:redstone_block")
        .console(BUILD, "setblock 3 64 0 minecraft:redstone_block")
        .console(BUILD, "give alice minecraft:redstone_lamp")
        .console(PLACE, "setblock 4 64 0 minecraft:redstone_lamp")
        .at(PLACE, "alice", Action::Use(1, 63, 0, Face::Up))
        .observe_block(LOOK, "alice", 1, 64, 0)
        .observe_block(LOOK, "alice", 4, 64, 0)
        .steps(LOOK + 2)
        .assert(|view| {
            let seen = view.blocks("alice");
            assert!(seen[0].contains("redstone_lamp[lit=true]"), "{seen:?}");
            assert!(seen[1].contains("redstone_lamp[lit=false]"), "{seen:?}");
        });
}
