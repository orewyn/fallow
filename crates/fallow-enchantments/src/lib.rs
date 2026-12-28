//! What vanilla's data says of an enchantment's levels, items and conflicts, which the
//! enchanting table, the anvil and `/enchant` share.
#![no_std]
#![forbid(unsafe_code)]

use fallow_tags::{Names, Tags};
use serde::Deserialize;

/// The rules of an enchantment's file that say where it can go.
#[derive(Debug, Deserialize)]
pub struct Rules {
    /// The highest level of vanilla.
    pub max_level: i32,
    /// The items that can hold it.
    pub supported_items: Names,
    /// The enchantments that cannot be on an item with it.
    #[serde(default)]
    pub exclusive_set: Names,
}

impl Rules {
    /// Whether the exclusive set names `other`. `tags` holds the enchantment tags.
    #[must_use]
    pub fn excludes(&self, tags: &Tags, other: &str) -> bool {
        tags.any_holds(self.exclusive_set.iter(), other)
    }
}

/// Whether two enchantments can be on one item, each with its ID. An enchantment is not
/// compatible with itself.
#[must_use]
pub fn compatible(tags: &Tags, first: (&str, &Rules), second: (&str, &Rules)) -> bool {
    first.0 != second.0 && !first.1.excludes(tags, second.0) && !second.1.excludes(tags, first.0)
}
