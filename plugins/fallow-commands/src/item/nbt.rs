//! Items as the NBT of a mob holds them.

use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

/// The keys of the compound `equipment`.
const SLOTS: [(&str, EquipmentSlot); 6] = [
    ("mainhand", EquipmentSlot::MainHand),
    ("offhand", EquipmentSlot::OffHand),
    ("feet", EquipmentSlot::Feet),
    ("legs", EquipmentSlot::Legs),
    ("chest", EquipmentSlot::Chest),
    ("head", EquipmentSlot::Head),
];

/// What the answer to a read of `equipment` holds.
pub(super) fn equipment(answer: &[Tag]) -> Vec<(EquipmentSlot, Item)> {
    let Some(Tag::Compound(worn)) = answer.first() else {
        return Vec::new();
    };
    SLOTS
        .iter()
        .filter_map(|&(key, slot)| Some((slot, item(worn.get(key)?)?)))
        .collect()
}

fn item(tag: &Tag) -> Option<Item> {
    let Tag::Compound(saved) = tag else {
        return None;
    };
    let Some(Tag::String(id)) = saved.get("id") else {
        return None;
    };
    let count = match saved.get("count") {
        Some(Tag::Int(count)) => u8::try_from(*count).ok()?,
        _ => 1,
    };
    let mut item = Item::new(id).count(count);
    if let Some(Tag::Compound(components)) = saved.get("components") {
        for (name, value) in components {
            item = match (name.as_str(), value) {
                ("minecraft:damage", Tag::Int(used)) => item.damage(u32::try_from(*used).ok()?),
                _ => item.component(name, value.clone()),
            };
        }
    }
    Some(item)
}
