//! Items as vanilla saves them in a block entity.

use alloc::collections::BTreeMap;
use alloc::string::ToString;

use orewyn::items::Item;
use orewyn::nbt::{Compound, Tag};

const DAMAGE: &str = "minecraft:damage";

/// Whether two stacks are of the same item with the same components.
#[must_use]
pub fn same_item(a: &Item, b: &Item) -> bool {
    let components = |i: &Item| -> BTreeMap<_, _> {
        i.components()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect()
    };
    a.is(b.id()) && a.used_durability() == b.used_durability() && components(a) == components(b)
}

/// The item of a saved stack.
pub(super) fn read(tag: &Tag) -> Option<Item> {
    let Tag::Compound(stack) = tag else {
        return None;
    };
    let Some(Tag::String(id)) = stack.get("id") else {
        return None;
    };
    let count = stack.get("count").and_then(Tag::int).unwrap_or(1);
    let mut item = Item::new(id).count(u8::try_from(count).unwrap_or(1));
    let Some(Tag::Compound(components)) = stack.get("components") else {
        return Some(item);
    };
    for (key, value) in components {
        item = if key == DAMAGE {
            let damage = value.int().and_then(|d| u32::try_from(d).ok());
            item.damage(damage.unwrap_or(0))
        } else {
            item.component(key, value.clone())
        };
    }
    Some(item)
}

/// The stack as vanilla saves it.
pub(super) fn write(item: &Item) -> Tag {
    let id = item.id();
    let id = if id.contains(':') {
        id.to_string()
    } else {
        alloc::format!("minecraft:{id}")
    };
    let mut stack = Compound::from([
        ("id".to_string(), Tag::String(id)),
        ("count".to_string(), Tag::Int(item.amount().into())),
    ]);
    let mut components: Compound = item
        .components()
        .map(|(k, v)| (k.to_string(), v.clone()))
        .collect();
    if item.used_durability() > 0 {
        let damage = i32::try_from(item.used_durability()).unwrap_or(i32::MAX);
        components.insert(DAMAGE.to_string(), Tag::Int(damage));
    }
    if !components.is_empty() {
        stack.insert("components".to_string(), Tag::Compound(components));
    }
    Tag::Compound(stack)
}
