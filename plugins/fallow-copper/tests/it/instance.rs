//! What a player sees: copper that the plugin claims ages, which no rule of Orewyn then does.

use orewyn::test::prelude::*;

/// Far apart, so that neither holds the other back.
const BLOCK: (i32, i32, i32) = (2, 64, 0);
const STAIRS: (i32, i32, i32) = (2, 64, 8);
const LAST: u64 = 300;

#[test]
fn copper_ages_and_keeps_its_shape() {
    let (x, y, z) = BLOCK;
    let (sx, sy, sz) = STAIRS;
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "setblock 2 64 0 minecraft:copper_block")
        .console(
            1,
            "setblock 2 64 8 minecraft:cut_copper_stairs[facing=east]",
        )
        .console(2, "gamerule random_tick_speed 4096")
        .observe_block(LAST, "alice", x, y, z)
        .observe_block(LAST, "alice", sx, sy, sz)
        .steps(LAST + 2)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("oxidized_copper"), "{seen}");
            assert!(seen.contains("oxidized_cut_copper_stairs"), "{seen}");
        });
}
