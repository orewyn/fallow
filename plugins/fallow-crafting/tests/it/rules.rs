//! The rules of the anvil, the smithing table, the campfire and the beacon.

#![allow(clippy::unwrap_used, reason = "a test fails loudly")]

use fallow_crafting::{
    Enchanting, Furnace, Registry, Smelting, Smithing, beacon_powers, beacon_reaches,
};
use orewyn::blocks::{Beacon, Forged};
use orewyn::chunks::tag::{Compound, Tag};
use orewyn::items::Item;
use orewyn::prelude::BlockPos;

use crate::data::{files, read};

const RECIPES: &str = "data/minecraft/recipe";

fn name(id: &str) -> &str {
    id.trim_start_matches("#minecraft:")
        .trim_start_matches("minecraft:")
}

fn report(item: &str) -> Vec<u8> {
    read(&format!("reports/items/{}.json", name(item)))
}

/// The anvil as the plugin fills it, with the reports of `items`.
pub(crate) fn anvil(items: &[&str]) -> Enchanting {
    let mut anvil = Enchanting::default();
    for file in files("data/minecraft/enchantment") {
        let id = format!("minecraft:{}", file.trim_end_matches(".json"));
        let json = read(&format!("data/minecraft/enchantment/{file}"));
        anvil.add_enchantment(&id, &json).unwrap();
    }
    for item in items {
        anvil.add_item(item, &report(item)).unwrap();
    }
    while let Some((registry, tag)) = anvil.missing_tag() {
        let tag = tag.to_owned();
        let folder = match registry {
            Registry::Block => "block",
            Registry::Enchantment => "enchantment",
            Registry::Item => "item",
        };
        let file = read(&format!("data/minecraft/tags/{folder}/{}.json", name(&tag)));
        anvil.add_tag(registry, &tag, &file).unwrap();
    }
    anvil
        .add_components(&read("reports/registries.json"))
        .unwrap();
    anvil
}

fn sword() -> Item {
    Item::new("minecraft:diamond_sword")
}

fn enchanted(item: Item, component: &str, id: &str, level: i32) -> Item {
    let levels = Compound::from([(format!("minecraft:{id}"), Tag::Int(level))]);
    item.component(component, Tag::Compound(levels))
}

fn book(id: &str, level: i32) -> Item {
    let book = Item::new("minecraft:enchanted_book");
    enchanted(book, "minecraft:stored_enchantments", id, level)
}

fn sharp(level: i32) -> Item {
    enchanted(sword(), "minecraft:enchantments", "sharpness", level)
}

/// The levels, the used items of the addition and the result.
fn taken(forged: Option<Forged>) -> (u32, u8, Item) {
    let forged = forged.unwrap();
    (forged.levels, forged.used, forged.becomes)
}

#[test]
fn material_mends_a_quarter_each() {
    let anvil = anvil(&["minecraft:diamond_sword"]);
    let diamonds = Item::new("minecraft:diamond").count(5);
    let worn = sword().damage(700);
    let (levels, used, result) = taken(anvil.forge(&worn, Some(&diamonds), "", false));
    // 700 - 390 - 310.
    assert_eq!((levels, used, result.used_durability()), (2, 2, 0));
    assert_eq!(result.get("minecraft:repair_cost"), Some(&Tag::Int(1)));
}

#[test]
fn enchantments_add_up_and_clash_as_in_vanilla() {
    let anvil = anvil(&["minecraft:diamond_sword"]);
    let with_book = anvil.forge(&sword(), Some(&book("sharpness", 3)), "", false);
    let (levels, used, result) = taken(with_book);
    assert_eq!((levels, used), (3, 1));
    assert_eq!(
        result.get("minecraft:enchantments"),
        sharp(3).get("minecraft:enchantments")
    );
    // Two of the same level make the next one.
    let (levels, _, result) = taken(anvil.forge(&sharp(2), Some(&sharp(2)), "", false));
    assert_eq!(levels, 3);
    assert_eq!(
        result.get("minecraft:enchantments"),
        sharp(3).get("minecraft:enchantments")
    );
    // Smite clashes with sharpness, and a sword takes no efficiency.
    for refused in [book("smite", 1), book("efficiency", 1)] {
        assert_eq!(anvil.forge(&sharp(1), Some(&refused), "", false), None);
    }
    let dirt = Item::new("minecraft:dirt");
    assert_eq!(anvil.forge(&sword(), Some(&dirt), "", false), None);
}

#[test]
fn a_name_costs_one_level_and_goes_with_an_empty_field() {
    let anvil = anvil(&["minecraft:diamond_sword"]);
    let old = sharp(1)
        .damage(5)
        .component("minecraft:repair_cost", Tag::Int(63));
    // A change of the name alone never costs too much, and does not raise the cost.
    let (levels, used, named) = taken(anvil.forge(&old, None, "Edge", false));
    assert_eq!((levels, used), (39, 0));
    assert_eq!(named.get("minecraft:repair_cost"), Some(&Tag::Int(63)));
    assert_eq!(anvil.forge(&named, None, "Edge", false), None);
    let (_, _, bare) = taken(anvil.forge(&named, None, " ", false));
    assert_eq!(bare, old);
}

#[test]
fn forty_levels_are_too_expensive_but_in_creative() {
    let anvil = anvil(&["minecraft:diamond_sword"]);
    let old = sword().component("minecraft:repair_cost", Tag::Int(39));
    let with_book = book("sharpness", 1);
    assert_eq!(anvil.forge(&old, Some(&with_book), "", false), None);
    let (levels, _, result) = taken(anvil.forge(&old, Some(&with_book), "", true));
    assert_eq!(levels, 40);
    assert_eq!(result.get("minecraft:repair_cost"), Some(&Tag::Int(79)));
}

/// The table as the plugin fills it, with the reports of `items`.
fn smithing(items: &[&str]) -> Smithing {
    let mut table = Smithing::default();
    for file in files(RECIPES) {
        let json = read(&format!("{RECIPES}/{file}"));
        table.add(&file, &json).unwrap();
    }
    while let Some(tag) = table.missing_tag().map(str::to_owned) {
        let file = read(&format!("data/minecraft/tags/item/{}.json", name(&tag)));
        table.add_tag(&tag, &file).unwrap();
    }
    table
        .add_components(&read("reports/registries.json"))
        .unwrap();
    for item in items {
        table.add_item(item, &report(item)).unwrap();
    }
    table
}

#[test]
fn netherite_keeps_the_damage_and_the_enchantments() {
    let table = smithing(&[]);
    let made = table.smith(&[
        Some(Item::new("minecraft:netherite_upgrade_smithing_template")),
        Some(sharp(5).damage(12)),
        Some(Item::new("minecraft:netherite_ingot")),
    ]);
    let made = made.unwrap();
    assert!(made.is("netherite_sword"), "{made:?}");
    assert_eq!(made.used_durability(), 12);
    assert_eq!(
        made.get("minecraft:enchantments"),
        sharp(5).get("minecraft:enchantments")
    );
}

#[test]
fn a_template_trims_armour_and_not_twice_the_same() {
    let table = smithing(&["minecraft:redstone"]);
    let places = |base| {
        [
            Some(Item::new("minecraft:coast_armor_trim_smithing_template")),
            Some(base),
            Some(Item::new("minecraft:redstone")),
        ]
    };
    let made = table.smith(&places(Item::new("minecraft:iron_chestplate")));
    let made = made.unwrap();
    let trim = Compound::from([
        ("material".into(), Tag::String("minecraft:redstone".into())),
        ("pattern".into(), Tag::String("minecraft:coast".into())),
    ]);
    assert_eq!(made.get("minecraft:trim"), Some(&Tag::Compound(trim)));
    assert_eq!(table.smith(&places(made)), None);
    assert_eq!(table.smith(&places(sword())), None);
}

#[test]
fn a_campfire_cooks_beef_in_600_ticks() {
    let mut smelting = Smelting::default();
    for file in files(RECIPES) {
        smelting.add(&read(&format!("{RECIPES}/{file}"))).unwrap();
    }
    let furnace = Furnace::of("minecraft:soul_campfire[lit=true]").unwrap();
    let cooked = smelting.cook(furnace, "minecraft:beef").unwrap();
    assert_eq!(
        (cooked.item.as_str(), cooked.time),
        ("minecraft:cooked_beef", 600)
    );
}

#[test]
fn a_full_pyramid_adds_the_second_power_and_reaches_fifty_blocks() {
    let beacon = |layers| Beacon {
        layers,
        primary: Some("speed".into()),
        secondary: Some("regeneration".into()),
    };
    let names = |layers| -> Vec<(String, u8, i32)> {
        let beacon = beacon(layers);
        let powers = beacon_powers(&beacon);
        powers
            .iter()
            .map(|p| (p.effect.to_owned(), p.amplifier, p.duration))
            .collect()
    };
    assert_eq!(names(1), [("speed".to_owned(), 0, 220)]);
    assert_eq!(
        names(4),
        [
            ("speed".to_owned(), 0, 340),
            ("regeneration".to_owned(), 0, 340)
        ]
    );
    let at = BlockPos::new(0, 64, 0);
    assert!(beacon_reaches(at, 4, [51.2, 320.0, -50.2]));
    assert!(!beacon_reaches(at, 4, [51.4, 64.0, 0.0]));
    assert!(!beacon_reaches(at, 4, [0.0, 12.0, 0.0]));
}
