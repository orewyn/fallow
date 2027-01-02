//! One offer of a villager, as vanilla saves it, and the reads of its saved data.

use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

pub(super) type Compound = alloc::collections::BTreeMap<String, Tag>;

/// One offer, as vanilla saves it. It keeps the keys that the rules do not read.
#[derive(Debug, Clone, PartialEq)]
pub struct Offer(pub(super) Compound);

pub(super) fn number(of: &Compound, key: &str, or: i32) -> i32 {
    match of.get(key) {
        Some(Tag::Byte(v)) => i32::from(*v),
        Some(Tag::Short(v)) => i32::from(*v),
        Some(Tag::Int(v)) => *v,
        _ => or,
    }
}

pub(super) fn text<'a>(of: &'a Compound, key: &str, or: &'a str) -> &'a str {
    match of.get(key) {
        Some(Tag::String(v)) => v,
        _ => or,
    }
}

pub(super) fn compound<'a>(of: &'a Compound, key: &str) -> Option<&'a Compound> {
    match of.get(key) {
        Some(Tag::Compound(v)) => Some(v),
        _ => None,
    }
}

/// The stack at `key`: `{id, count, components}`.
fn item(of: &Compound, key: &str) -> Option<MenuItem> {
    let stack = compound(of, key)?;
    let id = text(stack, "id", "");
    if id.is_empty() {
        return None;
    }
    let count = u8::try_from(number(stack, "count", 1)).ok()?;
    let mut item = MenuItem::new(id).count(count);
    for (component, value) in compound(stack, "components").into_iter().flatten() {
        item = item.component(component, value.clone());
    }
    Some(item)
}

impl Offer {
    /// The offer that `recipe`, an entry of `Offers.Recipes`, holds. `None` with no
    /// `buy` or no `sell`.
    #[must_use]
    pub fn read(recipe: &Tag) -> Option<Self> {
        let Tag::Compound(recipe) = recipe else {
            return None;
        };
        item(recipe, "buy")?;
        item(recipe, "sell")?;
        Some(Self(recipe.clone()))
    }

    /// The recipe to save.
    #[must_use]
    pub fn saved(&self) -> Tag {
        Tag::Compound(self.0.clone())
    }

    /// How often it was taken since the last restock.
    #[must_use]
    pub fn uses(&self) -> i32 {
        number(&self.0, "uses", 0)
    }

    /// What one trade of it gives. `None` for a count that no stack has.
    #[must_use]
    pub fn sold(&self) -> Option<Item> {
        item(&self.0, "sell")
    }

    /// The offer on a trade screen.
    #[must_use]
    pub fn on_screen(&self) -> Option<Trade> {
        let count = |key, or| u32::try_from(number(&self.0, key, or)).unwrap_or(0);
        let multiplier = match self.0.get("priceMultiplier") {
            Some(Tag::Float(f)) => *f,
            _ => 0.0,
        };
        let mut trade = Trade::new(item(&self.0, "buy")?, item(&self.0, "sell")?)
            .uses(count("uses", 0), count("maxUses", 4))
            .xp(count("xp", 1))
            .price(
                number(&self.0, "demand", 0),
                multiplier,
                number(&self.0, "specialPrice", 0),
            );
        if let Some(second) = item(&self.0, "buyB") {
            trade = trade.second(second);
        }
        Some(trade)
    }
}
