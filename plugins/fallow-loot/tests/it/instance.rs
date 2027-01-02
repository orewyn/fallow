//! The plugin on a real instance, where only its claim fills a container. Each
//! case is compared with vanilla's own fill.

use orewyn::test::prelude::*;

const TABLE: &str = "{LootTable:\"minecraft:chests/simple_dungeon\",LootTableSeed:4}";

/// The plugin under test.
fn plugin() -> Scenario {
    Scenario::new().plugin_under_test()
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

/// What vanilla puts into a container of 27 slots from [`TABLE`]: slot, item and count.
const CHEST: &[(u8, u32, u8)] = &[
    (1, 1085, 4),
    (2, 1240, 1),
    (3, 1041, 1),
    (5, 1282, 1),
    (6, 1041, 1),
    (7, 1240, 5),
    (9, 1240, 1),
    (13, 1087, 1),
    (15, 1283, 1),
    (16, 1282, 2),
    (17, 1485, 1),
    (18, 1283, 1),
    (19, 1432, 1),
    (20, 1089, 1),
    (21, 1087, 1),
    (22, 1085, 4),
    (25, 1041, 1),
    (26, 1432, 1),
];

/// The same of a dispenser, which has 9 slots.
const DISPENSER: &[(u8, u32, u8)] = &[
    (0, 1085, 8),
    (1, 1485, 1),
    (2, 1041, 3),
    (3, 1283, 2),
    (4, 1240, 7),
    (5, 1432, 1),
    (6, 1432, 1),
    (7, 1087, 2),
    (8, 1282, 3),
];

#[test]
fn an_opened_container_holds_the_loot_of_vanilla_in_the_same_slots() {
    for (block, vanilla) in [
        ("chest", CHEST),
        ("barrel", CHEST),
        ("dispenser", DISPENSER),
    ] {
        let ours = opened(plugin(), block);
        let stacks: Vec<String> = vanilla
            .iter()
            .map(|(slot, item, count)| {
                format!("({slot}, Stack {{ item: {item}, count: {count}, damage: 0 }})")
            })
            .collect();
        assert_eq!(ours, format!("[{}]", stacks.join(", ")), "{block}");
    }
}

#[test]
fn without_the_plugin_a_chest_stays_empty() {
    let shown = opened(Scenario::new(), "chest");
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
    assert!(!hopper_gets_loot(Scenario::new(), &chest));
}
