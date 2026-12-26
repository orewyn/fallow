//! Hunger, food and healing go as they did in vanilla: the same health, food, saturation,
//! exhaustion and use of an item on every tick of every difficulty, bit for bit. Cases,
//! recordings and most of this file are orewyn's.

#![allow(clippy::unwrap_used, clippy::panic, reason = "tests fail loudly")]

mod recorded;

use orewyn::test::Scenario;

#[test]
fn the_plugin_runs_with_a_player() {
    Scenario::new()
        .plugin_under_test()
        .player("Ann")
        .steps(5)
        .assert(|_| {});
}
