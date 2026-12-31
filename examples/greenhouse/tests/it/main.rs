//! The example on a real instance.

use orewyn::test::prelude::*;

#[test]
fn a_used_lapis_block_grows_the_wheat_on_it() {
    Scenario::new()
        .arena()
        .plugin_under_test()
        .player("alice")
        .console(1, "gamerule random_tick_speed 0")
        .console(1, "setblock 2 63 0 minecraft:lapis_block")
        .console(1, "setblock 2 64 0 minecraft:wheat")
        .at(3, "alice", Action::Use(2, 63, 0, Face::North))
        .observe_block(8, "alice", 2, 64, 0)
        .steps(10)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(
                seen.contains("wheat[age=") && !seen.contains("age=0"),
                "{seen}"
            );
        });
}

/// What `fallow:growth` grows names its cause, so this plugin can cancel it.
#[test]
fn wheat_above_a_sponge_does_not_grow() {
    Scenario::new()
        .arena()
        .plugin_under_test()
        .sibling("fallow-growth")
        .player("alice")
        .console(1, "setblock 2 62 0 minecraft:sponge")
        .console(1, "setblock 2 63 0 minecraft:farmland[moisture=7]")
        .console(1, "setblock 2 64 0 minecraft:wheat")
        .console(1, "setblock -2 63 0 minecraft:farmland[moisture=7]")
        .console(1, "setblock -2 64 0 minecraft:wheat")
        .console(2, "gamerule random_tick_speed 4096")
        .observe_block(300, "alice", 2, 64, 0)
        .observe_block(300, "alice", -2, 64, 0)
        .steps(302)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("wheat[age=0]"), "{seen}");
            assert!(seen.contains("wheat[age=7]"), "{seen}");
        });
}
