//! What a chest and a hand hold: what is taken out, and where it is put.

use alloc::vec::Vec;

use orewyn::inventory::Container;
use orewyn::items::Item;
use orewyn::nbt_data::Tag;

/// The most items of one errand.
const MOST: u8 = 16;

/// Whether one may put `item` into `chest`: it is empty or holds that item.
pub(super) fn welcomes(chest: &Container, item: &str) -> bool {
    chest.slots.is_empty() || chest.slots.iter().any(|(_, held)| held.is(item))
}

/// What is taken from the first slot that holds something: the slot, what stays in it and what
/// goes into the hand.
pub(super) fn take(chest: &Container) -> Option<(u8, Option<Item>, Item)> {
    let (slot, item) = chest.slots.iter().min_by_key(|(slot, _)| *slot)?;
    let taken = item.amount().min(MOST);
    let stays = item.amount() - taken;
    let rest = (stays > 0).then(|| item.clone().count(stays));
    Some((*slot, rest, item.clone().count(taken)))
}

/// Puts `hand` into `chest`, whose stacks of it hold at most `stack`: what each changed slot
/// holds then, and what is left in the hand.
pub(super) fn put(
    chest: &Container,
    hand: &Item,
    stack: u8,
) -> (Vec<(u8, Option<Item>)>, Option<Item>) {
    let mut changed = Vec::new();
    let mut left = hand.amount();
    for slot in 0..chest.size {
        if left == 0 {
            break;
        }
        let held = chest.slots.iter().find(|(s, _)| *s == slot);
        let Some((_, held)) = held else {
            changed.push((slot, Some(hand.clone().count(left))));
            left = 0;
            break;
        };
        let room = stack.saturating_sub(held.amount()).min(left);
        if room > 0 && held.clone().count(1) == hand.clone().count(1) {
            changed.push((slot, Some(held.clone().count(held.amount() + room))));
            left -= room;
        }
    }
    (changed, (left > 0).then(|| hand.clone().count(left)))
}

/// The item of the NBT that a save holds it as.
pub(crate) fn item(tag: &Tag) -> Option<Item> {
    let Tag::Compound(entry) = tag else {
        return None;
    };
    let Some(Tag::String(id)) = entry.get("id") else {
        return None;
    };
    let count = match entry.get("count") {
        Some(Tag::Int(n)) => u8::try_from(*n).ok()?,
        _ => 1,
    };
    let mut item = Item::new(id).count(count);
    if let Some(Tag::Compound(components)) = entry.get("components") {
        for (id, value) in components {
            item = item.component(id, value.clone());
        }
    }
    Some(item)
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;

    fn chest(slots: Vec<(u8, Item)>) -> Container {
        Container { size: 3, slots }
    }

    fn dirt(count: u8) -> Item {
        Item::new("minecraft:dirt").count(count)
    }

    #[test]
    fn at_most_sixteen_leave_the_first_full_slot() {
        let full = chest(vec![(2, dirt(5)), (1, dirt(40))]);
        assert_eq!(take(&full), Some((1, Some(dirt(24)), dirt(16))));
        assert_eq!(take(&chest(vec![(0, dirt(3))])), Some((0, None, dirt(3))));
        assert_eq!(take(&chest(vec![])), None);
    }

    #[test]
    fn a_load_fills_stacks_of_its_item_and_then_the_first_free_slot() {
        let held = chest(vec![(0, dirt(60))]);
        assert_eq!(
            put(&held, &dirt(16), 64),
            (vec![(0, Some(dirt(64))), (1, Some(dirt(12)))], None)
        );
        let other = Item::new("minecraft:stone").count(64);
        let full = chest(vec![(0, dirt(62)), (1, other.clone()), (2, other)]);
        assert_eq!(
            put(&full, &dirt(16), 64),
            (vec![(0, Some(dirt(64)))], Some(dirt(14)))
        );
        assert!(welcomes(&full, "minecraft:dirt") && welcomes(&chest(vec![]), "dirt"));
        assert!(!welcomes(&full, "minecraft:sand"));
    }
}
