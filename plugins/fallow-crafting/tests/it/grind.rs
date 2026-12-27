//! The grindstone over the extracted data. The harness's `ClickMenu` reaches plugin menus
//! only, so these hold the rules that the handler answers with.

#![allow(clippy::unwrap_used, reason = "a test fails loudly")]

use fallow_crafting::Enchanting;
use orewyn::blocks::Ground;
use orewyn::chunks::tag::{Compound, Tag};
use orewyn::items::Item;
use orewyn::random::Random;

use crate::rules::anvil;

fn enchanted(item: &str, component: &str, levels: &[(&str, i32)]) -> Item {
    let levels = levels
        .iter()
        .map(|(id, level)| (format!("minecraft:{id}"), Tag::Int(*level)))
        .collect::<Compound>();
    Item::new(item).component(component, Tag::Compound(levels))
}

fn sword(levels: &[(&str, i32)]) -> Item {
    enchanted("minecraft:diamond_sword", "minecraft:enchantments", levels)
}

fn grind(stone: &Enchanting, top: Item, bottom: Option<Item>) -> Option<Ground> {
    stone.grind(&[Some(top), bottom], &mut Random::seeded(1, 2, 3))
}

/// What `item` keeps: its curses and the cost of repair.
fn kept(item: &Item) -> (Option<Tag>, Option<Tag>) {
    let levels = item.get("minecraft:enchantments").cloned();
    (levels, item.get("minecraft:repair_cost").cloned())
}

#[test]
fn an_item_keeps_only_its_curses_and_pays_for_the_rest() {
    let stone = anvil(&["minecraft:diamond_sword"]);
    let name = Tag::String("Sting".into());
    let input = sword(&[("sharpness", 3), ("vanishing_curse", 1)])
        .component("minecraft:custom_name", name.clone())
        .damage(9);
    let ground = grind(&stone, input, None).unwrap();
    let curse = Compound::from([("minecraft:vanishing_curse".into(), Tag::Int(1))]);
    assert_eq!(
        kept(&ground.becomes),
        (Some(Tag::Compound(curse)), Some(Tag::Int(1)))
    );
    assert_eq!(ground.becomes.get("minecraft:custom_name"), Some(&name));
    assert_eq!(ground.becomes.used_durability(), 9);
    // Sharpness III costs 1 + 2 * 11 = 23, so vanilla gives 12 to 23 points.
    assert!((12..24).contains(&ground.experience), "{ground:?}");

    let only_curse = sword(&[("vanishing_curse", 1)]);
    assert_eq!(grind(&stone, only_curse, None).unwrap().experience, 0);
    assert_eq!(grind(&stone, sword(&[]), None), None);
}

#[test]
fn an_enchanted_book_without_curses_becomes_a_book() {
    let stone = anvil(&["minecraft:enchanted_book"]);
    let book = |levels: &[(&str, i32)]| {
        let component = "minecraft:stored_enchantments";
        enchanted("minecraft:enchanted_book", component, levels)
    };
    let ground = grind(&stone, book(&[("sharpness", 1)]), None).unwrap();
    assert_eq!(ground.becomes, Item::new("minecraft:book"));
    let cursed = grind(&stone, book(&[("binding_curse", 1)]), None).unwrap();
    assert!(cursed.becomes.is("enchanted_book"));
}

#[test]
fn two_worn_items_become_one_with_the_curses_of_both() {
    let stone = anvil(&["minecraft:diamond_sword", "minecraft:iron_sword"]);
    let top = sword(&[("vanishing_curse", 1), ("sharpness", 1)]).damage(1500);
    let bottom = sword(&[("binding_curse", 1), ("unbreaking", 1)]).damage(1500);
    let ground = grind(&stone, top, Some(bottom)).unwrap();
    // 61 left each and 78 of the 1561 more.
    assert_eq!(ground.becomes.used_durability(), 1561 - 200);
    let curses = Compound::from([
        ("minecraft:binding_curse".into(), Tag::Int(1)),
        ("minecraft:vanishing_curse".into(), Tag::Int(1)),
    ]);
    assert_eq!(
        kept(&ground.becomes),
        (Some(Tag::Compound(curses)), Some(Tag::Int(3)))
    );
    let other = Item::new("minecraft:iron_sword");
    assert_eq!(grind(&stone, sword(&[]), Some(other)), None);
}
