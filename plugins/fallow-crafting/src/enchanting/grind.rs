//! What a grindstone makes of its two slots and the experience that it gives, as in vanilla.

use alloc::string::String;
use alloc::vec::Vec;

use orewyn::blocks::Ground;
use orewyn::chunks::tag::{Compound, Tag};
use orewyn::items::Item;
use orewyn::random::Random;

use super::facts::{BOOK, REPAIR_COST, holder, levels};
use super::{CURSES, Enchanting};

impl Enchanting {
    /// What a grindstone makes of the items in its top and bottom slots, and the experience
    /// that a take gives, as a `#[orewyn::grind]` handler answers it. One enchanted item
    /// loses its enchantments but the curses. Two of one kind that wear become one, with
    /// what both have left and 5 % more. `None` where the two make nothing.
    ///
    /// The experience is drawn from `random`, for the enchantments that are not curses.
    ///
    /// The enchantments, both items and the tags that the data names must be added, and
    /// [`add_components`](Self::add_components).
    ///
    /// ```
    /// use fallow_crafting::Enchanting;
    /// use orewyn::items::Item;
    /// use orewyn::random::Random;
    ///
    /// let mut stone = Enchanting::default();
    /// stone.add_item("minecraft:shears", br#"{"components": {"minecraft:max_damage": 238}}"#)?;
    /// stone.add_components(br#"{"minecraft:data_component_type":
    ///     {"entries": {"minecraft:enchantments": {}}}}"#)?;
    /// let worn = || Some(Item::new("minecraft:shears").damage(200));
    /// let ground = stone.grind(&[worn(), worn()], &mut Random::seeded(1, 2, 3));
    /// let ground = ground.map(|g| (g.becomes.used_durability(), g.experience));
    /// assert_eq!(ground, Some((151, 0)));
    /// # Ok::<(), fallow_crafting::Error>(())
    /// ```
    #[must_use]
    pub fn grind(&self, items: &[Option<Item>; 2], random: &mut Random) -> Option<Ground> {
        if items.iter().flatten().any(|item| item.amount() > 1) {
            return None;
        }
        let becomes = match items {
            [Some(top), Some(bottom)] => self.merge(top, bottom)?,
            [Some(one), None] | [None, Some(one)] => {
                let enchantments = levels(one);
                if enchantments.is_empty() {
                    return None;
                }
                self.strip(one, one, enchantments)?
            }
            [None, None] => return None,
        };
        let experience = self.experience(items, random);
        Some(Ground {
            becomes,
            experience,
        })
    }

    /// Two of one item as one, or as a stack of two for items that do not wear.
    fn merge(&self, top: &Item, bottom: &Item) -> Option<Item> {
        if top.id() != bottom.id() {
            return None;
        }
        let report = self.items.get(top.id())?;
        let max = report.max_damage;
        let mut merged = top.clone();
        if max > 0 && top.get("minecraft:unbreakable").is_none() {
            let left = |item: &Item| max.saturating_sub(item.used_durability());
            let left = left(top) + left(bottom) + max * 5 / 100;
            merged = merged.damage(max.saturating_sub(left));
        } else if report.max_stack < 2 || top != bottom {
            return None;
        } else {
            merged = merged.count(2);
        }
        let mut enchantments = levels(top);
        for (id, level) in levels(bottom) {
            if !enchantments.iter().any(|have| have.0 == id) {
                enchantments.push((id, level));
            }
        }
        self.strip(top, &merged, enchantments)
    }

    fn is_curse(&self, id: &str) -> bool {
        self.enchantment_tags.holds(CURSES, id)
    }

    /// `made` with the components of `from`, only the curses of `enchantments` and the cost
    /// of repair that those leave. An enchanted book without curses is a book.
    fn strip(&self, from: &Item, made: &Item, enchantments: Vec<(String, i32)>) -> Option<Item> {
        let curses: Compound = enchantments
            .into_iter()
            .filter(|(id, _)| self.is_curse(id))
            .map(|(id, level)| (id, Tag::Int(level)))
            .collect();
        let id = if from.is(BOOK) && curses.is_empty() {
            "minecraft:book"
        } else {
            from.id()
        };
        let bare = Item::new(id)
            .count(made.amount())
            .damage(made.used_durability());
        let left_out = [holder(from), REPAIR_COST];
        let mut item = self.components.carry(from, bare, &left_out)?;
        if !curses.is_empty() {
            let cost = curses
                .iter()
                .fold(0_i32, |cost, _| cost.saturating_mul(2).saturating_add(1));
            item = item
                .component(holder(from), Tag::Compound(curses))
                .component(REPAIR_COST, Tag::Int(cost));
        }
        Some(item)
    }

    /// Vanilla's draw between half and all of the lowest costs of what is taken off.
    fn experience(&self, items: &[Option<Item>; 2], random: &mut Random) -> u32 {
        let worth: i32 = items
            .iter()
            .flatten()
            .flat_map(levels)
            .filter(|(id, _)| !self.is_curse(id))
            .filter_map(|(id, level)| {
                let cost = self.enchantments.get(&id)?.min_cost;
                Some(cost.base + cost.per_level_above_first * (level - 1))
            })
            .sum();
        let half = u32::try_from(worth).unwrap_or(0).div_ceil(2);
        let drawn = u32::try_from(random.below(half.into())).unwrap_or(0);
        half + drawn
    }
}
