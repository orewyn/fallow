//! The enchanting table as vanilla's data says it: what it reads here, and what its
//! buttons offer in [`offers`].

mod anvil;
mod facts;
mod grind;
mod offers;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use fallow_enchantments::Rules;
use serde::Deserialize;

use crate::components::Components;

use crate::report::Report;
use fallow_tags::{Names, Tags};

/// The enchantments that a table can give.
const TABLE: &str = "#minecraft:in_enchanting_table";
/// The enchantments that a grindstone leaves on an item.
const CURSES: &str = "#minecraft:curse";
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

impl Registry {
    /// The folder of the registry's tags in vanilla's data.
    #[must_use]
    pub const fn folder(self) -> &'static str {
        match self {
            Self::Block => "block",
            Self::Enchantment => "enchantment",
            Self::Item => "item",
        }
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
    #[serde(flatten)]
    rules: Rules,
    /// The levels that each of its levels costs at an anvil.
    #[serde(default)]
    anvil_cost: i32,
    min_cost: Cost,
    max_cost: Cost,
    primary_items: Option<Names>,
}

/// The data of the enchanting table, the anvil and the grindstone: enchantments, items and
/// the tags that they name. It makes no host call.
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
    items: BTreeMap<String, Report>,
    components: Components,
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
        self.items.insert(id.into(), Report::read(json)?);
        Ok(())
    }

    /// Adds the component types of the game from vanilla's `reports/registries.json`, which
    /// [`forge`](Self::forge) needs to take a name away.
    ///
    /// # Errors
    ///
    /// The file is no registry report.
    pub fn add_components(&mut self, json: &[u8]) -> Result<(), crate::Error> {
        self.components = Components::read(json)?;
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
            e.rules.supported_items.iter().chain(primary)
        });
        let materials = self.items.values().flat_map(|i| i.repairable.iter());
        let items = items.chain(materials);
        let exclusive = all().flat_map(|e| e.rules.exclusive_set.iter());
        let enchantments = [TABLE, CURSES].into_iter().chain(exclusive);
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
        self.tags_of(registry).add(tag, json)
    }

    /// Gives the tag `tag`, with its `#`, the members that the instance merged from its
    /// data packs.
    pub fn set_tag(&mut self, registry: Registry, tag: &str, members: Vec<String>) {
        self.tags_of(registry).insert(tag, members);
    }

    fn tags_of(&mut self, registry: Registry) -> &mut Tags {
        match registry {
            Registry::Block => &mut self.blocks,
            Registry::Enchantment => &mut self.enchantment_tags,
            Registry::Item => &mut self.item_tags,
        }
    }
}
