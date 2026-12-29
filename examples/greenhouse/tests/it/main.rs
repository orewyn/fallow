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
