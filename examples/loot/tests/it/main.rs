//! The library on a real instance.

use std::collections::BTreeMap;

use orewyn::test::prelude::*;

/// The items of a `/peek` answer with their counts, however they are spread.
fn totals(said: &str) -> BTreeMap<&str, u32> {
    let mut totals = BTreeMap::new();
    for entry in said.split(' ').skip(1) {
        let rest = entry.split_once(':').unwrap_or_default().1;
        let (item, count) = rest.rsplit_once(':').unwrap_or_default();
        *totals.entry(item).or_default() += count.parse::<u32>().unwrap_or(0);
    }
    totals
}

/// A library chest of a stronghold, whose table has enchanted books.
const CHEST: &str = "chest{LootTable:\"minecraft:chests/stronghold_library\",LootTableSeed:7}";

#[test]
fn a_stocked_chest_holds_the_loot_of_its_table_before_anyone_opens_it() {
    Scenario::new()
        .arena()
        .plugin_under_test()
        // Orewyn fills no chest that is opened: `fallow:loot` does.
        .sibling("fallow-loot")
        .player("alice")
        .console(1, &format!("setblock 2 64 0 minecraft:{CHEST}"))
        .at(3, "alice", Action::Command("stock 2 64 0".into()))
        .at(5, "alice", Action::Command("peek 2 64 0".into()))
        .at(6, "alice", Action::Command("stock 2 64 0".into()))
        // Vanilla rolls the same chest when it is opened.
        .console(7, &format!("setblock 2 64 2 minecraft:{CHEST}"))
        .at(9, "alice", Action::Use(2, 64, 2, Face::Up))
        .at(11, "alice", Action::Command("peek 2 64 2".into()))
        .steps(14)
        .assert(|view| {
            let said = view.messages("alice");
            assert_eq!(said.len(), 4, "{said:?}");
            assert_eq!((said[0], said[2]), ("stocked", "no loot there"), "{said:?}");
            let (ours, vanilla) = (totals(said[1]), totals(said[3]));
            assert!(ours.contains_key("minecraft:enchanted_book*"), "{said:?}");
            assert_eq!(ours, vanilla, "{said:?}");
        });
}

#[test]
fn both_halves_of_a_double_chest_get_their_loot() {
    let half = |kind: &str| {
        format!(
            "minecraft:chest[facing=north,type={kind}]\
             {{LootTable:\"minecraft:chests/simple_dungeon\",LootTableSeed:11}}"
        )
    };
    Scenario::new()
        .arena()
        .plugin_under_test()
        .player("alice")
        .console(1, &format!("setblock 1 64 0 {} strict", half("left")))
        .console(1, &format!("setblock 2 64 0 {} strict", half("right")))
        .at(3, "alice", Action::Command("stock 2 64 0".into()))
        .at(5, "alice", Action::Command("peek 2 64 0".into()))
        .steps(8)
        .assert(|view| {
            let said = view.messages("alice");
            let slot = |e: &str| e.split(':').next().and_then(|s| s.parse::<u8>().ok());
            let held = said.last().copied().unwrap_or_default();
            let slots: Vec<u8> = held.split(' ').filter_map(slot).collect();
            assert!(slots.iter().any(|s| *s < 27), "{said:?}");
            assert!(slots.iter().any(|s| *s >= 27), "{said:?}");
        });
}
