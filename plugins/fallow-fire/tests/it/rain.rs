//! What a player sees of fire in the rain: it goes out, unless it burns on for ever.

use orewyn::test::prelude::*;

/// Long enough for some thirty ticks of each fire, of which rain lets none pass.
const LAST: u64 = 600;

#[test]
fn rain_puts_out_fire_that_does_not_burn_for_ever() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "weather rain")
        .console(1, "setblock 2 63 0 minecraft:netherrack")
        .console(1, "setblock -2 63 0 minecraft:oak_log")
        // The rain takes a while to set in.
        .console(60, "setblock 2 64 0 minecraft:fire")
        .console(60, "setblock -2 64 0 minecraft:fire")
        .observe_block(LAST, "alice", 2, 64, 0)
        .observe_block(LAST, "alice", -2, 64, 0)
        .steps(LAST + 2)
        .assert(|view| {
            let seen = view.blocks("alice");
            let at = |prefix: &str| seen.iter().find(|b| b.starts_with(prefix)).unwrap();
            assert!(at("2,64,0 ").contains("minecraft:fire"), "{seen:?}");
            assert!(at("-2,64,0 ").ends_with("minecraft:air"), "{seen:?}");
        });
}
