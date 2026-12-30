//! With the plugin off and `vanilla:growth` off nothing grows; the plugin needs no rule of Orewyn.

use orewyn::test::prelude::*;

const LAST: u64 = 300;

fn wheat(scenario: Scenario, then: &'static str) {
    scenario
        .without("vanilla:growth")
        .arena()
        .player("alice")
        .console(1, "setblock 2 63 0 minecraft:farmland[moisture=7]")
        .console(1, "setblock 2 64 0 minecraft:wheat")
        .console(2, "gamerule random_tick_speed 4096")
        .observe_block(LAST, "alice", 2, 64, 0)
        .steps(LAST + 2)
        .assert(move |view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains(then), "{seen}");
        });
}

#[test]
fn nothing_grows_without_the_plugin() {
    wheat(Scenario::new(), "wheat[age=0]");
}

#[test]
fn the_plugin_grows_wheat_with_orewyns_rules_off() {
    wheat(Scenario::new().plugin_under_test(), "wheat[age=7]");
}

/// A dispenser gives bone meal to a sweet berry bush, which does something else when clicked.
#[test]
fn the_plugin_takes_bone_meal_from_a_dispenser() {
    let dispenser = "setblock 1 64 0 minecraft:dispenser[facing=east]{Items:[{Slot:0b,id:\"minecraft:bone_meal\"}]}";
    Scenario::new()
        .plugin_under_test()
        .without("vanilla:growth")
        .arena()
        .player("alice")
        .console(1, "gamerule random_tick_speed 0")
        .console(1, "setblock 2 63 0 minecraft:grass_block")
        .console(1, "setblock 2 64 0 minecraft:sweet_berry_bush")
        .console(2, dispenser)
        .console(3, "setblock 0 64 0 minecraft:redstone_block")
        .observe_block(20, "alice", 2, 64, 0)
        .steps(22)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("sweet_berry_bush[age=1]"), "{seen}");
        });
}
