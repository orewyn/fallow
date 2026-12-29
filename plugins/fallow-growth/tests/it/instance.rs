//! What a player sees: wheat and a sapling that the plugin claims grow, which no rule of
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
