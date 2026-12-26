//! The enchanting table as vanilla's data says it: what it reads here, and what its
//! buttons offer in [`offers`].

mod offers;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use serde::Deserialize;

use crate::tags::Tags;

/// The enchantments that a table can give.
const TABLE: &str = "#minecraft:in_enchanting_table";
/// The blocks that give a table power.
const PROVIDERS: &str = "#minecraft:enchantment_power_provider";
/// The blocks that let the power through.
const TRANSMITTERS: &str = "#minecraft:enchantment_power_transmitter";

/// A registry whose tags the rules name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Registry {
    /// Blocks.
    Block,
    /// Enchantments.
    Enchantment,
    /// Items.
    Item,
}

/// One name or tag, or a list of them.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Names {
    One(String),
    Any(Vec<String>),
}

impl Default for Names {
    fn default() -> Self {
        Self::Any(Vec::new())
    }
}

impl Names {
    fn iter(&self) -> impl Iterator<Item = &str> {
        match self {
            Self::One(one) => core::slice::from_ref(one),
            Self::Any(any) => any,
        }
        .iter()
        .map(String::as_str)
    }
}

/// The level window of an enchantment: `base` for level 1, more for each level above.
#[derive(Debug, Clone, Copy, Deserialize)]
struct Cost {
    base: i32,
    per_level_above_first: i32,
}

#[derive(Debug, Deserialize)]
struct Enchantment {
    weight: i32,
    max_level: i32,
    min_cost: Cost,
    max_cost: Cost,
    supported_items: Names,
    primary_items: Option<Names>,
    #[serde(default)]
    exclusive_set: Names,
}

#[derive(Deserialize)]
struct ItemReport {
    components: Components,
}

#[derive(Deserialize)]
struct Components {
    #[serde(rename = "minecraft:enchantable")]
    enchantable: Option<Enchantable>,
}

#[derive(Deserialize)]
struct Enchantable {
    value: i32,
}

/// The data of the enchanting table: enchantments, the enchantability of items and the
/// tags that both name. It makes no host call.
///
/// Add every enchantment, then the tags until [`missing_tag`](Self::missing_tag) is `None`,
/// and each item before it is asked about.
///
/// ```
/// use fallow_crafting::{Enchanting, Registry};
/// use orewyn::items::Item;
///
/// let mut table = Enchanting::default();
/// table.add_enchantment("minecraft:unbreaking", br##"{"weight": 5, "max_level": 3,
///     "min_cost": {"base": 5, "per_level_above_first": 8},
///     "max_cost": {"base": 55, "per_level_above_first": 8},
///     "supported_items": "minecraft:shears"}"##)?;
/// table.add_item("minecraft:shears",
///     br#"{"components": {"minecraft:enchantable": {"value": 1}}}"#)?;
/// table.add_tag(Registry::Enchantment, "#minecraft:in_enchanting_table",
///     br#"{"values": ["minecraft:unbreaking"]}"#)?;
/// let offers = table.offers(&Item::new("minecraft:shears"), 42, 15);
/// assert_eq!(offers[2].as_ref().map(|offer| offer.needs), Some(30));
/// # Ok::<(), fallow_crafting::Error>(())
/// ```
#[derive(Debug, Default)]
pub struct Enchanting {
    enchantments: BTreeMap<String, Enchantment>,
    /// By item; `None` for one that no table enchants.
    items: BTreeMap<String, Option<i32>>,
    blocks: Tags,
    enchantment_tags: Tags,
    item_tags: Tags,
}

impl Enchanting {
    /// Adds the enchantment `id` from its file of vanilla's data.
    ///
    /// # Errors
    ///
    /// The file is no enchantment.
    pub fn add_enchantment(&mut self, id: &str, json: &[u8]) -> Result<(), crate::Error> {
        self.enchantments
            .insert(id.into(), serde_json::from_slice(json)?);
        Ok(())
    }

    /// Adds the item `id` from its file of vanilla's `reports/items`.
    ///
    /// # Errors
    ///
    /// The file is no item report.
    pub fn add_item(&mut self, id: &str, json: &[u8]) -> Result<(), crate::Error> {
        let report: ItemReport = serde_json::from_slice(json)?;
        let value = report.components.enchantable.map(|e| e.value);
        self.items.insert(id.into(), value);
        Ok(())
    }

    /// Whether [`add_item`](Self::add_item) was called for `id`.
    #[must_use]
    pub fn has_item(&self, id: &str) -> bool {
        self.items.contains_key(id)
    }

    /// A tag, with its `#`, that the data names and that has no values yet.
    #[must_use]
    pub fn missing_tag(&self) -> Option<(Registry, &str)> {
        let all = || self.enchantments.values();
        let items = all().flat_map(|e| {
            let primary = e.primary_items.iter().flat_map(Names::iter);
            e.supported_items.iter().chain(primary)
        });
        let exclusive = all().flat_map(|e| e.exclusive_set.iter());
        let enchantments = core::iter::once(TABLE).chain(exclusive);
        let blocks = [PROVIDERS, TRANSMITTERS].into_iter();
        let item = self.item_tags.missing(items);
        item.map(|tag| (Registry::Item, tag))
            .or_else(|| {
                let tag = self.enchantment_tags.missing(enchantments);
                tag.map(|tag| (Registry::Enchantment, tag))
            })
            .or_else(|| {
                self.blocks
                    .missing(blocks)
                    .map(|tag| (Registry::Block, tag))
            })
    }

    /// Gives the tag `tag`, with its `#`, the values of its file of vanilla's data.
    ///
    /// # Errors
    ///
    /// The file is no tag.
    pub fn add_tag(
        &mut self,
        registry: Registry,
        tag: &str,
        json: &[u8],
    ) -> Result<(), crate::Error> {
        let tags = match registry {
            Registry::Block => &mut self.blocks,
            Registry::Enchantment => &mut self.enchantment_tags,
            Registry::Item => &mut self.item_tags,
        };
        tags.add(tag, json)
    }
}
