//! The plugin on a real instance.
//!
//! A test instance cannot turn `vanilla:loot` off, so Orewyn fills the chest
//! as it opens and the plugin writes over that. Both roll the same seed, but
//! the plugin spreads it over other slots.

use orewyn::test::prelude::*;

const CHEST: &str = "setblock 2 64 0 minecraft:chest\
                     {LootTable:\"minecraft:chests/simple_dungeon\",LootTableSeed:4}";

/// What `alice` sees when she opens the chest a second time.
fn reopened(scenario: Scenario) -> String {
    let run = scenario
        .arena()
        .player("alice")
        .console(1, CHEST)
        .at(3, "alice", Action::Use(2, 64, 0, Face::Up))
        .at(6, "alice", Action::Use(2, 64, 0, Face::Up))
        .steps(9)
        .execute();
    let shown = run.map(|r| {
        let windows = r.log.of_kind("inventory");
        // Window 0 is what alice carries.
        let again = windows
            .iter()
            .find(|o| o.step == 6 && !o.value.starts_with("0 "));
        again.map(|o| o.value.clone()).unwrap_or_default()
    });
    shown.unwrap_or_default()
}

/// The slots of a shown window, without its number.
fn slots(window: &str) -> &str {
    window.split_once(' ').unwrap_or_default().1
}

#[test]
fn an_opened_chest_holds_the_loot_that_the_plugin_placed() {
    let ours = reopened(Scenario::new().plugin_under_test());
    let vanilla = reopened(Scenario::new());
    assert!(ours.contains("Stack"), "{ours}");
    assert!(vanilla.contains("Stack"), "{vanilla}");
    assert_ne!(slots(&ours), slots(&vanilla));
}
