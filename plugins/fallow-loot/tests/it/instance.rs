//! The plugin on a real instance, with `vanilla:loot` off, so that only the
//! claim fills a container. Each case is compared with vanilla's own fill.

use orewyn::test::prelude::*;

const TABLE: &str = "{LootTable:\"minecraft:chests/simple_dungeon\",LootTableSeed:4}";

/// The plugin under test in place of vanilla's loot.
fn plugin() -> Scenario {
    Scenario::new().plugin_under_test().without("vanilla:loot")
}

/// The slots of what `alice` sees when she opens `block` at 2 64 0.
fn opened(scenario: Scenario, block: &str) -> String {
    let run = scenario
        .arena()
        .player("alice")
        .console(1, &format!("setblock 2 64 0 minecraft:{block}{TABLE}"))
        .at(3, "alice", Action::Use(2, 64, 0, Face::Up))
        .steps(6)
        .execute();
    let shown = run.map(|r| {
        let windows = r.log.of_kind("inventory");
        // Window 0 is what alice carries.
        let window = windows.iter().find(|o| !o.value.starts_with("0 "));
        let slots = window.and_then(|o| o.value.split_once(' '));
        slots.map(|(_, slots)| slots.to_owned()).unwrap_or_default()
    });
    shown.unwrap_or_default()
}

#[test]
fn an_opened_container_holds_the_loot_of_vanilla_in_the_same_slots() {
    for block in ["chest", "barrel", "dispenser"] {
        let ours = opened(plugin(), block);
        assert!(ours.contains("Stack"), "{block}: {ours}");
        assert_eq!(ours, opened(Scenario::new(), block), "{block}");
    }
}

#[test]
fn without_the_plugin_and_vanilla_loot_a_chest_stays_empty() {
    let shown = opened(Scenario::new().without("vanilla:loot"), "chest");
    assert!(!shown.contains("Stack"), "{shown}");
}

/// Whether a hopper under what `command` puts at 2 64 0 took loot from it
/// before any player opened it.
fn hopper_gets_loot(scenario: Scenario, command: &str) -> bool {
    let run = scenario
        .arena()
        .player("alice")
        .console(1, "setblock 2 63 0 minecraft:hopper")
        .console(2, command)
        .at(40, "alice", Action::Use(2, 63, 0, Face::North))
        .steps(43)
        .execute();
    run.is_ok_and(|r| {
        let windows = r.log.of_kind("inventory");
        windows
            .iter()
            .any(|o| !o.value.starts_with("0 ") && o.value.contains("Stack"))
    })
}

#[test]
fn a_chest_that_nobody_opened_gets_its_loot_when_a_hopper_uses_it() {
    let chest = format!("setblock 2 64 0 minecraft:chest{TABLE}");
    assert!(hopper_gets_loot(plugin(), &chest));
    let none = Scenario::new().without("vanilla:loot");
    assert!(!hopper_gets_loot(none, &chest));
}
