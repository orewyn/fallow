//! What a player sees: a used gold block is no longer where it was.

use orewyn::test::prelude::*;

#[test]
fn a_used_gold_block_jumps_away() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "tp alice 0.5 64 0.5")
        .console(2, "setblock 2 64 0 minecraft:gold_block")
        .at(10, "alice", Action::Use(2, 64, 0, Face::Up))
        .observe_block(30, "alice", 2, 64, 0)
        .steps(32)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("air"), "{seen}");
        });
}
