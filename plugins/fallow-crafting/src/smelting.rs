//! Cooking in furnaces as vanilla's data says it.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use serde::Deserialize;

use orewyn::blocks::Smelted;
use orewyn::items::Item;
use orewyn::recipe::Cooker;

use fallow_tags::Tags;

use fallow_tags::Names;

#[derive(Deserialize)]
struct Header {
    r#type: String,
}

#[derive(Deserialize)]
struct Recipe {
    ingredient: Names,
    result: Outcome,
    cookingtime: Option<u16>,
    experience: Option<f32>,
}

#[derive(Deserialize)]
struct Outcome {
    id: String,
    count: Option<u8>,
}

/// The kind of furnace or campfire, which cooks its own recipes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Furnace {
    /// `minecraft:furnace`.
    Furnace,
    /// `minecraft:blast_furnace`.
    Blast,
    /// `minecraft:smoker`.
    Smoker,
    /// `minecraft:campfire` or `minecraft:soul_campfire`.
    Campfire,
}

impl Furnace {
    /// The furnace of a block state name such as `minecraft:smoker[lit=false]`.
    #[must_use]
    pub fn of(state: &str) -> Option<Self> {
        match state.split('[').next()? {
            "minecraft:furnace" => Some(Self::Furnace),
            "minecraft:blast_furnace" => Some(Self::Blast),
            "minecraft:smoker" => Some(Self::Smoker),
            "minecraft:campfire" | "minecraft:soul_campfire" => Some(Self::Campfire),
            _ => None,
        }
    }

    /// The station that `ctx.cooking_recipe` asks the recipes of the instance for.
    #[must_use]
    pub const fn cooker(self) -> Cooker {
        match self {
            Self::Furnace => Cooker::Furnace,
            Self::Blast => Cooker::BlastFurnace,
            Self::Smoker => Cooker::Smoker,
            Self::Campfire => Cooker::Campfire,
        }
    }

    /// The furnace that cooks recipes of this `type`, and their ticks when they say none.
    fn cooking(kind: &str) -> Option<(Self, u16)> {
        match kind {
            "minecraft:smelting" => Some((Self::Furnace, 200)),
            "minecraft:blasting" => Some((Self::Blast, 100)),
            "minecraft:smoking" => Some((Self::Smoker, 100)),
            "minecraft:campfire_cooking" => Some((Self::Campfire, 100)),
            _ => None,
        }
    }
}

/// What one item becomes in a furnace.
#[derive(Debug, Clone, PartialEq)]
pub struct Cooked {
    /// The item that comes out.
    pub item: String,
    /// How many of it.
    pub count: u8,
    /// The ticks that it cooks.
    pub time: u16,
    /// The experience for it.
    pub experience: f32,
}

/// Cooking recipes and the item tags that they name.
#[derive(Debug, Default)]
pub struct Smelting {
    /// By furnace, then by ingredient: an item, or a tag with its `#`.
    recipes: BTreeMap<Furnace, BTreeMap<String, Cooked>>,
    tags: Tags,
}

impl Smelting {
    /// Adds a recipe file of vanilla's data. A recipe that no furnace cooks is left out.
    ///
    /// # Errors
    ///
    /// The file is no recipe.
    pub fn add(&mut self, json: &[u8]) -> Result<(), crate::Error> {
        let header: Header = serde_json::from_slice(json)?;
        let Some((furnace, default_time)) = Furnace::cooking(&header.r#type) else {
            return Ok(());
        };
        let recipe: Recipe = serde_json::from_slice(json)?;
        let cooked = Cooked {
            item: recipe.result.id,
            count: recipe.result.count.unwrap_or(1),
            time: recipe.cookingtime.unwrap_or(default_time),
            experience: recipe.experience.unwrap_or(0.0),
        };
        let recipes = self.recipes.entry(furnace).or_default();
        for choice in recipe.ingredient.iter() {
            recipes.insert(choice.into(), cooked.clone());
        }
        Ok(())
    }

    /// A tag, such as `#minecraft:logs`, that a recipe or a tag names and that has no items
    /// yet.
    #[must_use]
    pub fn missing_tag(&self) -> Option<&str> {
        let named = self.recipes.values().flat_map(BTreeMap::keys);
        let named = named.map(String::as_str);
        self.tags.missing(named)
    }

    /// Gives the tag `tag`, with its `#`, the values of its file of vanilla's data.
    ///
    /// # Errors
    ///
    /// The file is no tag.
    pub fn add_tag(&mut self, tag: &str, json: &[u8]) -> Result<(), crate::Error> {
        self.tags.add(tag, json)
    }

    /// Gives the tag `tag`, with its `#`, the members that the instance merged from its
    /// data packs.
    pub fn set_tag(&mut self, tag: &str, members: Vec<String>) {
        self.tags.insert(tag, members);
    }

    /// What `item` becomes in `furnace`.
    #[must_use]
    pub fn cook(&self, furnace: Furnace, item: &str) -> Option<&Cooked> {
        let recipes = self.recipes.get(&furnace)?;
        // A recipe of a tag of the item comes first: `#` sorts before every name.
        let tags = self.tags.holding(item);
        tags.tags()
            .chain([item])
            .find_map(|choice| recipes.get(choice))
    }

    /// What `item` becomes in `furnace`, as a `#[orewyn::smelt]` handler answers it.
    #[must_use]
    pub fn smelted(&self, furnace: Furnace, item: &str) -> Option<Smelted> {
        let cooked = self.cook(furnace, item)?;
        Some(Smelted {
            becomes: Item::new(&cooked.item).count(cooked.count),
            time: cooked.time,
            experience: cooked.experience,
        })
    }
}
