//! The rules over the extracted data: the offers are the ones that orewyn's own table
//! gives for the same item, seed and bookshelves.

#![allow(clippy::unwrap_used, clippy::panic, reason = "a test fails loudly")]

use std::path::PathBuf;

use fallow_crafting::{Enchanting, Registry};
use orewyn::blocks::EnchantOffer;
use orewyn::chunks::tag::{Compound, Tag};
use orewyn::items::Item;

/// The extracted data of the run. `cargo orewyn test` names it only when the SDK's own
/// checkout has none; else it is this repository's `data`.
fn data() -> PathBuf {
    let own = || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla");
    let root = std::env::var_os("OREWYN_DATA_DIR").map_or_else(own, PathBuf::from);
    let versions = std::fs::read_dir(&root).into_iter().flatten().flatten();
    let found = versions.map(|v| v.path()).find(|v| v.join("data").is_dir());
    found.unwrap_or_else(|| root.join("no-vanilla-data"))
}

fn read(path: &str) -> Vec<u8> {
    let path = data().join(path);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The table as the plugin fills it, with `items`.
fn table(items: &[&str]) -> Enchanting {
    let mut table = Enchanting::default();
    let folder = data().join("data/minecraft/enchantment");
    for file in std::fs::read_dir(folder).unwrap() {
        let file = file.unwrap().path();
        let id = format!("minecraft:{}", file.file_stem().unwrap().to_string_lossy());
        table
            .add_enchantment(&id, &std::fs::read(&file).unwrap())
            .unwrap();
    }
    while let Some((registry, tag)) = table.missing_tag() {
        let tag = tag.to_owned();
        let folder = match registry {
            Registry::Block => "block",
            Registry::Enchantment => "enchantment",
            Registry::Item => "item",
        };
        let name = tag.trim_start_matches("#minecraft:");
        let file = read(&format!("data/minecraft/tags/{folder}/{name}.json"));
        table.add_tag(registry, &tag, &file).unwrap();
    }
    for item in items {
        let name = item.trim_start_matches("minecraft:");
        let report = read(&format!("reports/items/{name}.json"));
        table.add_item(item, &report).unwrap();
    }
    table
}

/// A button as `level:enchantment=level,...`.
fn shown(offer: Option<&EnchantOffer>) -> String {
    let Some(offer) = offer else {
        return "0:".into();
    };
    let component = if offer.becomes.is("enchanted_book") {
        "minecraft:stored_enchantments"
    } else {
        "minecraft:enchantments"
    };
    let Some(Tag::Compound(levels)) = offer.becomes.get(component) else {
        panic!("no {component}");
    };
    let levels: Vec<String> = levels
        .iter()
        .map(|(id, level)| match level {
            Tag::Int(level) => format!("{}={level}", id.trim_start_matches("minecraft:")),
            other => panic!("{other:?}"),
        })
        .collect();
    format!("{}:{}", offer.needs, levels.join(","))
}

#[test]
fn a_table_offers_what_orewyn_offers_for_the_seed() {
    let cases = [
        (
            "minecraft:diamond_sword",
            42,
            15,
            [
                "4:sharpness=1",
                "9:sharpness=2",
                "30:knockback=2,sweeping_edge=3",
            ],
        ),
        // A book keeps one enchantment fewer and becomes an enchanted book.
        (
            "minecraft:book",
            42,
            15,
            ["4:power=1", "9:lunge=1", "30:bane_of_arthropods=4"],
        ),
        (
            "minecraft:golden_boots",
            -1,
            7,
            [
                "3:protection=2",
                "6:fire_protection=1,unbreaking=2",
                "14:depth_strider=2,protection=2,unbreaking=3",
            ],
        ),
        // The third button offers nothing.
        (
            "minecraft:diamond_pickaxe",
            987_654_321,
            0,
            ["1:efficiency=1,unbreaking=1", "5:unbreaking=1", "0:"],
        ),
    ];
    let table = table(&cases.map(|(item, ..)| item));
    for (item, seed, shelves, expected) in cases {
        let offers = table.offers(&Item::new(item), seed, shelves);
        let seen = offers.each_ref().map(|offer| shown(offer.as_ref()));
        assert_eq!(seen, expected, "{item}");
        for (lapis, offer) in (1..).zip(&offers) {
            let price = offer.as_ref().map(|o| (o.levels, o.lapis));
            assert_eq!(price, offer.as_ref().map(|_| (u32::from(lapis), lapis)));
        }
    }
}

#[test]
fn an_item_that_is_enchanted_already_or_that_no_table_enchants_gets_no_offers() {
    let table = table(&["minecraft:diamond_sword", "minecraft:stick"]);
    let mut levels = Compound::new();
    levels.insert("minecraft:sharpness".into(), Tag::Int(1));
    let enchanted = Item::new("minecraft:diamond_sword")
        .component("minecraft:enchantments", Tag::Compound(levels));
    for item in [enchanted, Item::new("minecraft:stick")] {
        assert_eq!(table.offers(&item, 42, 15), [None, None, None]);
    }
}

#[test]
fn bookshelves_count_through_what_lets_their_power_through() {
    let table = table(&[]);
    let ring = |between: &'static str| {
        table.bookshelves(move |[x, _, z]| {
            let name = if x.abs() == 2 || z.abs() == 2 {
                "minecraft:bookshelf"
            } else {
                between
            };
            Some(name.into())
        })
    };
    assert_eq!(ring("minecraft:air"), 32);
    assert_eq!(ring("minecraft:stone"), 0);
}
