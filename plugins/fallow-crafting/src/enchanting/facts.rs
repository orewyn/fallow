//! What an anvil and a grindstone read of an item.

use alloc::string::String;
use alloc::vec::Vec;

use orewyn::chunks::tag::Tag;
use orewyn::items::Item;

pub(super) const BOOK: &str = "minecraft:enchanted_book";
pub(super) const NAME: &str = "minecraft:custom_name";
pub(super) const REPAIR_COST: &str = "minecraft:repair_cost";

/// A change of the custom name.
#[derive(PartialEq)]
pub(super) enum Rename<'a> {
    Keep,
    Clear,
    Set(&'a str),
}

/// The component that holds the enchantments of `item`.
pub(super) fn holder(item: &Item) -> &'static str {
    if item.is(BOOK) {
        "minecraft:stored_enchantments"
    } else {
        "minecraft:enchantments"
    }
}

fn number(tag: Option<&Tag>) -> Option<i64> {
    match tag? {
        Tag::Byte(n) => Some(i64::from(*n)),
        Tag::Short(n) => Some(i64::from(*n)),
        Tag::Int(n) => Some(i64::from(*n)),
        Tag::Long(n) => Some(*n),
        _ => None,
    }
}

pub(super) fn levels(item: &Item) -> Vec<(String, i32)> {
    let Some(Tag::Compound(levels)) = item.get(holder(item)) else {
        return Vec::new();
    };
    let levels = levels.iter().filter_map(|(id, level)| {
        let level = i32::try_from(number(Some(level))?).ok()?;
        Some((id.clone(), level))
    });
    levels.collect()
}

/// The levels that earlier anvil work adds.
pub(super) fn repair_cost(item: &Item) -> u32 {
    let cost = number(item.get(REPAIR_COST)).unwrap_or(0);
    u32::try_from(cost).unwrap_or(0)
}

/// The plain text of a text component.
fn plain(text: &Tag) -> String {
    match text {
        Tag::String(s) => s.clone(),
        Tag::List(list) => list.iter().map(plain).collect(),
        Tag::Compound(c) => {
            let own = match c.get("text") {
                Some(Tag::String(s)) => s.as_str(),
                _ => "",
            };
            let extra = c.get("extra").map(plain).unwrap_or_default();
            alloc::format!("{own}{extra}")
        }
        _ => String::new(),
    }
}

/// The change of the custom name that the typed text asks for.
pub(super) fn rename<'a>(item: &Item, typed: &'a str) -> Rename<'a> {
    let name = item.get(NAME).map(plain);
    if typed.trim().is_empty() {
        return name.map_or(Rename::Keep, |_| Rename::Clear);
    }
    if name.as_deref() == Some(typed) {
        Rename::Keep
    } else {
        Rename::Set(typed)
    }
}
