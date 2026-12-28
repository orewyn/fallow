//! Stacks of loot tables as items, and where a mob wears them.

use alloc::vec::Vec;

use orewyn::chunks::Tag;
use orewyn::items::EquipmentSlot;
use orewyn::items::Item;
use orewyn::loot::LootStack;
use serde_json::Value;

/// A stack of a loot roll as an item, with its components.
#[must_use]
pub fn item(stack: &LootStack) -> Item {
    let count = u8::try_from(stack.count).unwrap_or(99).min(99);
    let item = Item::new(&stack.item).count(count);
    let Ok(Value::Object(components)) = serde_json::from_str(&stack.components) else {
        return item;
    };
    components
        .iter()
        .fold(item, |item, (id, value)| match component(value) {
            Some(tag) => item.component(id, tag),
            None => item,
        })
}

/// A component as JSON in the form an item holds, as vanilla converts it.
fn component(value: &Value) -> Option<Tag> {
    Some(match value {
        Value::Null => return None,
        Value::Bool(b) => Tag::Byte(i8::from(*b)),
        Value::Number(n) => match n.as_i64() {
            Some(v) => i32::try_from(v).map_or(Tag::Long(v), Tag::Int),
            None => Tag::Double(n.as_f64()?),
        },
        Value::String(s) => Tag::String(s.clone()),
        Value::Array(items) => Tag::List(items.iter().filter_map(component).collect()),
        Value::Object(map) => Tag::Compound(
            map.iter()
                .filter_map(|(k, v)| Some((k.clone(), component(v)?)))
                .collect(),
        ),
    })
}

/// The slot for each of the items of an equipment table: armour by its name,
/// the rest in the main hand.
#[must_use]
pub fn worn(items: Vec<Item>) -> Vec<(EquipmentSlot, Option<Item>)> {
    let slot = |item: &Item| {
        let id = item.id();
        [
            ("_helmet", EquipmentSlot::Head),
            ("_chestplate", EquipmentSlot::Chest),
            ("_leggings", EquipmentSlot::Legs),
            ("_boots", EquipmentSlot::Feet),
        ]
        .into_iter()
        .find_map(|(end, slot)| id.ends_with(end).then_some(slot))
        .unwrap_or(EquipmentSlot::MainHand)
    };
    items.into_iter().map(|i| (slot(&i), Some(i))).collect()
}
