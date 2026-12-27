//! What the two inputs of an anvil make and what it costs, as in vanilla.

use alloc::string::String;
use alloc::vec::Vec;

use orewyn::blocks::Forged;
use orewyn::chunks::tag::{Compound, Tag};
use orewyn::items::Item;

use super::Enchanting;
use facts::{Rename, holder, levels, rename, repair_cost};

mod facts;

/// The levels from which an anvil gives a survival player nothing.
const TOO_EXPENSIVE: u64 = 40;
const BOOK: &str = "minecraft:enchanted_book";
const NAME: &str = "minecraft:custom_name";
const REPAIR_COST: &str = "minecraft:repair_cost";

/// What the second input does to the first.
struct Work {
    damage: u32,
    cost: u64,
    materials: u8,
    enchantments: Vec<(String, i32)>,
}

/// Repairs with material: a quarter of the durability for each item.
fn mend(work: &mut Work, max: u32, count: u8) -> Option<()> {
    let mut step = work.damage.min(max / 4);
    if step == 0 {
        return None;
    }
    while step > 0 && work.materials < count {
        work.damage -= step;
        work.cost += 1;
        work.materials += 1;
        step = work.damage.min(max / 4);
    }
    Some(())
}

/// Repairs with another of the same item: what both have left, and 12 % more.
fn join(work: &mut Work, max: u32, input: &Item, addition: &Item) {
    let left = u64::from(max.saturating_sub(input.used_durability()))
        + u64::from(max.saturating_sub(addition.used_durability()))
        + u64::from(max) * 12 / 100;
    let damage = u32::try_from(u64::from(max).saturating_sub(left)).unwrap_or(0);
    if damage < work.damage {
        work.damage = damage;
        work.cost += 2;
    }
}

impl Enchanting {
    /// What an anvil makes of `input` and `addition` with `name` typed in its field, and the
    /// levels and items of the addition that a take uses, as a `#[orewyn::forge]` handler
    /// answers it. `None` when the two make nothing or cost a survival player 40 levels or
    /// more.
    ///
    /// The enchantments, the item `input` and the tags that both name must be added, and
    /// [`add_components`](Self::add_components) to take a name away.
    ///
    /// ```
    /// use fallow_crafting::Enchanting;
    /// use orewyn::items::Item;
    ///
    /// let mut anvil = Enchanting::default();
    /// anvil.add_item("minecraft:shears", br#"{"components": {"minecraft:max_damage": 238}}"#)?;
    /// let worn = Item::new("minecraft:shears").damage(200);
    /// let forged = anvil.forge(&worn, Some(&Item::new("minecraft:shears")), "", false);
    /// let forged = forged.map(|f| (f.levels, f.used, f.becomes.used_durability()));
    /// assert_eq!(forged, Some((2, 1, 0)));
    /// # Ok::<(), fallow_crafting::Error>(())
    /// ```
    #[must_use]
    pub fn forge(
        &self,
        input: &Item,
        addition: Option<&Item>,
        name: &str,
        creative: bool,
    ) -> Option<Forged> {
        let mut work = Work {
            damage: input.used_durability(),
            cost: 0,
            materials: 0,
            enchantments: levels(input),
        };
        let added_cost = addition.map_or(0, repair_cost);
        if let Some(addition) = addition {
            self.apply(&mut work, input, addition, creative)?;
        }
        let name = rename(input, name);
        let renaming = u64::from(name != Rename::Keep);
        work.cost = work.cost.saturating_add(renaming);
        if work.cost == 0 {
            return None;
        }
        let only_rename = renaming == work.cost;
        let prior = u64::from(repair_cost(input)) + u64::from(added_cost);
        let mut price = prior.saturating_add(work.cost);
        price = price.min(u64::from(i32::MAX.unsigned_abs()));
        if only_rename {
            price = price.min(TOO_EXPENSIVE - 1);
        }
        if price >= TOO_EXPENSIVE && !creative {
            return None;
        }
        let mut kept = repair_cost(input).max(added_cost);
        if !only_rename {
            kept = kept.saturating_mul(2).saturating_add(1);
        }
        let used = match addition {
            _ if work.materials > 0 => work.materials,
            Some(addition) if !only_rename => addition.amount(),
            _ => 0,
        };
        Some(Forged {
            becomes: self.reforged(input, work, kept, &name)?,
            levels: u32::try_from(price).ok()?,
            used,
        })
    }

    /// Puts the second input on the first; `None` if the two make nothing.
    fn apply(&self, work: &mut Work, input: &Item, addition: &Item, creative: bool) -> Option<()> {
        let report = self.items.get(input.id());
        let max = report.map_or(0, |r| r.max_damage);
        let damageable = max > 0 && input.get("minecraft:unbreakable").is_none();
        let repairs = |r: &crate::report::Report| {
            self.item_tags.any_holds(r.repairable.iter(), addition.id())
        };
        if damageable && report.is_some_and(repairs) {
            return mend(work, max, addition.amount());
        }
        let stored = addition.is(BOOK);
        if !stored {
            if !damageable || input.id() != addition.id() {
                return None;
            }
            join(work, max, input, addition);
        }
        self.combine(work, input, addition, creative)
    }

    /// Adds the enchantments of the second input; `None` if it has some and none fits.
    fn combine(
        &self,
        work: &mut Work,
        input: &Item,
        addition: &Item,
        creative: bool,
    ) -> Option<()> {
        let (mut fitted, mut refused) = (false, false);
        for (id, level) in levels(addition) {
            let Some(rule) = self.enchantments.get(&id) else {
                continue;
            };
            let have = work.enchantments.iter().find(|e| e.0 == id).map(|e| e.1);
            let level = match have {
                Some(have) if have == level => level.saturating_add(1),
                have => have.unwrap_or(0).max(level),
            };
            let supported = self
                .item_tags
                .any_holds(rule.supported_items.iter(), input.id());
            let mut fits = supported || creative || input.is(BOOK);
            for (other, _) in &work.enchantments {
                if *other != id && !self.compatible(&id, other) {
                    fits = false;
                    work.cost += 1;
                }
            }
            if !fits {
                refused = true;
                continue;
            }
            fitted = true;
            let level = level.min(rule.max_level);
            let each = if addition.is(BOOK) {
                (rule.anvil_cost / 2).max(1)
            } else {
                rule.anvil_cost
            };
            match work.enchantments.iter_mut().find(|e| e.0 == id) {
                Some(e) => e.1 = level,
                None => work.enchantments.push((id, level)),
            }
            work.cost += u64::try_from(each.saturating_mul(level)).unwrap_or(0);
            // A stack is not enchanted as one.
            if input.amount() > 1 {
                work.cost = TOO_EXPENSIVE;
            }
        }
        (fitted || !refused).then_some(())
    }

    /// `input` with what the work changes.
    fn reforged(&self, input: &Item, work: Work, kept: u32, name: &Rename<'_>) -> Option<Item> {
        let mut item = input.clone().damage(work.damage);
        if *name == Rename::Clear {
            let bare = Item::new(input.id()).count(input.amount());
            item = self
                .components
                .carry(input, bare.damage(work.damage), NAME)?;
        }
        if let Rename::Set(name) = name {
            item = item.component(NAME, Tag::String((*name).into()));
        }
        if kept > 0 {
            let kept = i32::try_from(kept).unwrap_or(i32::MAX);
            item = item.component(REPAIR_COST, Tag::Int(kept));
        }
        if !work.enchantments.is_empty() {
            let levels: Compound = work
                .enchantments
                .into_iter()
                .map(|(id, level)| (id, Tag::Int(level)))
                .collect();
            item = item.component(holder(input), Tag::Compound(levels));
        }
        Some(item)
    }
}
