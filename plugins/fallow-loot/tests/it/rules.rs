//! The rules that need no instance.

use fallow_loot::{Unfilled, place, slots, twin};
use orewyn::loot::LootStack;
use orewyn::nbt::{self, Tag};
use orewyn::random::Random;

fn stack(item: &str, count: u32) -> LootStack {
    LootStack {
        item: item.into(),
        count,
        components: "{}".into(),
    }
}

fn compound(entries: &[(&str, Tag)]) -> Vec<u8> {
    let entries = entries
        .iter()
        .map(|(n, t)| ((*n).into(), t.clone()))
        .collect();
    let mut out = vec![10];
    nbt::write_payload(&Tag::Compound(entries), &mut out);
    out
}

#[test]
fn placing_keeps_every_item_and_splits_stacks_over_free_slots() {
    let stacks = vec![stack("minecraft:bread", 17), stack("minecraft:saddle", 1)];
    let free: Vec<u8> = (3..27).collect();
    let placed = place(stacks, free.clone(), &mut Random::seeded(1, 2, 3));
    assert!(placed.len() > 2, "{placed:?}");
    let bread: u32 = placed
        .iter()
        .filter(|p| p.1.item == "minecraft:bread")
        .map(|p| p.1.count)
        .sum();
    assert_eq!(bread, 17);
    let mut used: Vec<u8> = placed.iter().map(|p| p.0).collect();
    used.sort_unstable();
    used.dedup();
    assert_eq!(used.len(), placed.len());
    assert!(used.iter().all(|s| free.contains(s)));
}

#[test]
fn stacks_beyond_the_last_slot_are_dropped() {
    let stacks = vec![stack("minecraft:bone", 1); 7];
    let placed = place(stacks, (0..5).collect(), &mut Random::seeded(0, 0, 0));
    assert_eq!(placed.len(), 5);
}

#[test]
fn a_filled_block_entity_loses_its_table_and_keeps_what_it_held() {
    let held = Tag::Compound(vec![
        ("Slot".into(), Tag::Byte(0)),
        ("id".into(), Tag::String("minecraft:stick".into())),
        ("count".into(), Tag::Int(1)),
    ]);
    let nbt_in = compound(&[
        ("id", Tag::String("minecraft:chest".into())),
        ("Items", Tag::List(vec![held.clone()])),
        ("LootTable", Tag::String("minecraft:chests/x".into())),
        ("LootTableSeed", Tag::Long(-3)),
    ]);
    let unfilled = Unfilled::read(&nbt_in).unwrap();
    assert_eq!(
        (unfilled.table.as_str(), unfilled.seed),
        ("minecraft:chests/x", -3)
    );
    let mut book = stack("minecraft:enchanted_book", 1);
    book.components = r#"{"minecraft:stored_enchantments":{"minecraft:mending":1}}"#.into();
    let out = unfilled.filled(vec![book], 27, &mut Random::seeded(0, 0, 0));
    assert_eq!(Unfilled::read(&out), None);
    let Some(Tag::List(items)) = nbt::read_unnamed(&out).unwrap().get("Items").cloned() else {
        panic!("no items");
    };
    assert_eq!(items[0], held);
    assert_ne!(items[1].get("Slot"), Some(&Tag::Byte(0)));
    let level = items[1]
        .get("components")
        .and_then(|c| c.get("minecraft:stored_enchantments"))
        .and_then(|c| c.get("minecraft:mending"));
    assert_eq!(level, Some(&Tag::Byte(1)));
}

#[test]
fn the_containers_of_structures_have_their_slots() {
    assert_eq!(slots("minecraft:chest"), Some(27));
    assert_eq!(slots("minecraft:trapped_chest"), Some(27));
    assert_eq!(slots("minecraft:barrel"), Some(27));
    assert_eq!(slots("minecraft:dispenser"), Some(9));
    assert_eq!(slots("minecraft:ender_chest"), None);
    assert_eq!(slots("minecraft:suspicious_sand"), None);
}

#[test]
fn a_half_of_a_double_chest_names_its_twin() {
    let state = |facing: &str, half: &str| {
        format!("minecraft:chest[facing={facing},type={half},waterlogged=false]")
    };
    assert_eq!(twin(&state("north", "left")), Some([1, 0, 0]));
    assert_eq!(twin(&state("north", "right")), Some([-1, 0, 0]));
    assert_eq!(twin(&state("east", "left")), Some([0, 0, 1]));
    assert_eq!(twin(&state("north", "single")), None);
    assert_eq!(twin("minecraft:barrel[facing=up,open=false]"), None);
}
