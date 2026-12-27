//! What the three buttons of a table offer, by the draws of vanilla for the player's seed.

use crate::tags::Names;
use alloc::string::String;
use alloc::vec::Vec;

use fallow_random::Lcg48;
use orewyn::blocks::EnchantOffer;
use orewyn::chunks::tag::{Compound, Tag};
use orewyn::items::Item;

use super::{Cost, Enchanting, Enchantment, PROVIDERS, TABLE, TRANSMITTERS};

/// The most bookshelves that count.
const MOST_BOOKSHELVES: i32 = 15;
const BOOK: &str = "minecraft:book";
/// The components of a book that its enchanted book keeps.
const KEPT_BY_A_BOOK: [&str; 5] = [
    "minecraft:custom_data",
    "minecraft:custom_name",
    "minecraft:item_name",
    "minecraft:lore",
    "minecraft:repair_cost",
];

impl Cost {
    fn at(self, level: i32) -> i32 {
        self.base + self.per_level_above_first * (level - 1)
    }
}

impl Enchantment {
    /// The highest level whose cost window holds `cost`.
    fn level_for(&self, cost: i32) -> Option<i32> {
        (1..=self.max_level)
            .rev()
            .find(|l| cost >= self.min_cost.at(*l) && cost <= self.max_cost.at(*l))
    }
}

/// An enchantment that may be drawn, or was.
#[derive(Clone, Copy)]
struct Candidate<'a> {
    id: &'a str,
    enchantment: &'a Enchantment,
    level: i32,
}

/// Draws one by weight from `available` into `selected`.
fn take_weighted<'a>(
    available: &[Candidate<'a>],
    random: &mut Lcg48,
    selected: &mut Vec<Candidate<'a>>,
) {
    let total = available
        .iter()
        .fold(0_i32, |sum, c| sum.saturating_add(c.enchantment.weight));
    if total <= 0 {
        return;
    }
    let mut left = random.int_below(total);
    for candidate in available {
        left -= candidate.enchantment.weight;
        if left < 0 {
            selected.push(*candidate);
            return;
        }
    }
}

/// The cost of the button `slot`, 0 for one that would cost less than its place.
fn cost(random: &mut Lcg48, slot: i32, shelves: i32) -> i32 {
    let base = random.int_below(8) + 1 + (shelves >> 1) + random.int_below(shelves + 1);
    let cost = match slot {
        0 => (base / 3).max(1),
        1 => base * 2 / 3 + 1,
        _ => base.max(shelves * 2),
    };
    if cost < slot + 1 { 0 } else { cost }
}

/// The cost that the enchantments are drawn for: the button's, moved by the item's
/// enchantability and up to 15 % either way.
fn power(random: &mut Lcg48, cost: i32, enchantability: i32) -> i32 {
    let spread = enchantability / 4 + 1;
    let cost = cost + 1 + random.int_below(spread) + random.int_below(spread);
    let factor = (random.float() + random.float() - 1.0) * 0.15;
    #[expect(clippy::cast_precision_loss, reason = "costs are small")]
    let cost = cost as f32;
    // Rounds half up; the value is never negative.
    #[expect(clippy::cast_possible_truncation, reason = "costs are small")]
    let rounded = (f64::from(cost + cost * factor) + 0.5) as i32;
    rounded.max(1)
}

/// What `item` becomes with `drawn`: a book turns into an enchanted book.
fn enchanted(item: &Item, drawn: &[Candidate<'_>]) -> Item {
    let levels: Compound = drawn
        .iter()
        .map(|c| (String::from(c.id), Tag::Int(c.level.min(255))))
        .collect();
    if !item.is(BOOK) {
        return item
            .clone()
            .component("minecraft:enchantments", Tag::Compound(levels));
    }
    let mut book = Item::new("minecraft:enchanted_book").count(item.amount());
    for component in KEPT_BY_A_BOOK {
        if let Some(value) = item.get(component) {
            book = book.component(component, value.clone());
        }
    }
    book.component("minecraft:stored_enchantments", Tag::Compound(levels))
}

impl Enchanting {
    /// The bookshelves that reach a table: two blocks out and up to one up, with room
    /// between them and the table. `block` names the block or block state at an offset
    /// from the table, or `None` where it is not known.
    pub fn bookshelves(&self, mut block: impl FnMut([i32; 3]) -> Option<String>) -> i32 {
        let mut is = |at, tag| {
            block(at).is_some_and(|state| {
                let name = state.split('[').next().unwrap_or_default();
                self.blocks.holds(tag, name)
            })
        };
        let mut count = 0;
        for x in -2..=2_i32 {
            for z in -2..=2_i32 {
                if x.abs() != 2 && z.abs() != 2 {
                    continue;
                }
                for y in 0..=1 {
                    let powers = is([x, y, z], PROVIDERS) && is([x / 2, y, z / 2], TRANSMITTERS);
                    count += i32::from(powers);
                }
            }
        }
        count
    }

    /// The buttons of a table for `item`, top first, with the enchantment seed of the
    /// player. None for an item that is enchanted already, that no table enchants or that
    /// was not added.
    #[must_use]
    pub fn offers(&self, item: &Item, seed: i32, bookshelves: i32) -> [Option<EnchantOffer>; 3] {
        let none = [None, None, None];
        let enchanted_already = matches!(
            item.get("minecraft:enchantments"),
            Some(Tag::Compound(levels)) if !levels.is_empty()
        );
        let Some(enchantability) = self.items.get(item.id()).and_then(|i| i.enchantability) else {
            return none;
        };
        if enchanted_already {
            return none;
        }
        let shelves = bookshelves.clamp(0, MOST_BOOKSHELVES);
        let mut random = Lcg48::new(i64::from(seed));
        // All three costs are drawn before the first enchantment.
        let costs = [0, 1, 2].map(|slot| cost(&mut random, slot, shelves));
        let mut slot = 0;
        costs.map(|cost| {
            let button = slot;
            slot += 1;
            let needs = u32::try_from(cost).ok().filter(|&needs| needs > 0)?;
            let mut random = Lcg48::new(i64::from(seed.wrapping_add(i32::from(button))));
            let power = power(&mut random, cost, enchantability);
            let drawn = self.draw(&mut random, item, power);
            (!drawn.is_empty()).then(|| EnchantOffer {
                needs,
                levels: u32::from(button) + 1,
                lapis: button + 1,
                becomes: enchanted(item, &drawn),
            })
        })
    }

    /// The enchantments that a table of `power` puts on `item`.
    fn draw<'a>(&'a self, random: &mut Lcg48, item: &Item, mut power: i32) -> Vec<Candidate<'a>> {
        let book = item.is(BOOK);
        let fits = |e: &Enchantment| {
            let holds = |names: &Names| self.item_tags.any_holds(names.iter(), item.id());
            book || (holds(&e.supported_items) && e.primary_items.as_ref().is_none_or(holds))
        };
        let mut available: Vec<Candidate<'a>> = self
            .enchantment_tags
            .members(TABLE)
            .into_iter()
            .filter_map(|id| {
                let enchantment = self.enchantments.get(id)?;
                let level = enchantment.level_for(power).filter(|_| fits(enchantment))?;
                Some(Candidate {
                    id,
                    enchantment,
                    level,
                })
            })
            .collect();
        let mut drawn = Vec::new();
        if available.is_empty() {
            return drawn;
        }
        take_weighted(&available, random, &mut drawn);
        while random.int_below(50) <= power {
            if let Some(last) = drawn.last() {
                available.retain(|other| self.compatible(last.id, other.id));
            }
            if available.is_empty() {
                break;
            }
            take_weighted(&available, random, &mut drawn);
            power /= 2;
        }
        if book && drawn.len() > 1 {
            let bound = i32::try_from(drawn.len()).unwrap_or(1);
            if let Ok(dropped) = usize::try_from(random.int_below(bound)) {
                drawn.remove(dropped);
            }
        }
        drawn
    }

    /// Whether two enchantments can be on one item. Both must be known.
    pub(super) fn compatible(&self, a: &str, b: &str) -> bool {
        let (Some(first), Some(second)) = (self.enchantments.get(a), self.enchantments.get(b))
        else {
            return false;
        };
        a != b
            && !self
                .enchantment_tags
                .any_holds(first.exclusive_set.iter(), b)
            && !self
                .enchantment_tags
                .any_holds(second.exclusive_set.iter(), a)
    }
}
