//! What a player sees: the blocks that the plugin claims grow and change, which no rule of
//! Orewyn then does.

use orewyn::test::prelude::*;

const LAST: u64 = 300;

#[test]
fn wheat_on_wet_farmland_grows() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "setblock 2 63 0 minecraft:farmland[moisture=7]")
        .console(1, "setblock 2 64 0 minecraft:wheat")
        .console(2, "gamerule random_tick_speed 4096")
        .observe_block(LAST, "alice", 2, 64, 0)
        .steps(LAST + 2)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("wheat[age=7]"), "{seen}");
        });
}

/// A grown pumpkin stem on farmland, turned toward its pumpkin, which `change` then touches.
fn beside_an_attached_stem(change: &str, then: &'static str) {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "gamerule random_tick_speed 0")
        .console(1, "setblock 2 63 0 minecraft:farmland[moisture=7]")
        .console(1, "setblock 3 64 0 minecraft:pumpkin")
        .console(
            2,
            "setblock 2 64 0 minecraft:attached_pumpkin_stem[facing=east]",
        )
        .console(5, change)
        .observe_block(20, "alice", 2, 64, 0)
        .steps(22)
        .assert(move |view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains(then), "{seen}");
        });
}

#[test]
fn a_stem_lets_go_of_a_removed_fruit() {
    beside_an_attached_stem(
        "setblock 3 64 0 minecraft:air",
        "minecraft:pumpkin_stem[age=7]",
    );
}

#[test]
fn an_attached_stem_breaks_without_farmland() {
    beside_an_attached_stem("setblock 2 63 0 minecraft:dirt", "minecraft:air");
}

/// A dispenser gives bone meal to a sweet berry bush, which does something else when clicked.
#[test]
fn the_plugin_takes_bone_meal_from_a_dispenser() {
    let dispenser = "setblock 1 64 0 minecraft:dispenser[facing=east]{Items:[{Slot:0b,id:\"minecraft:bone_meal\"}]}";
    Scenario::new()
        .plugin_under_test()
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
