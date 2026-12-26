//! Cooking in furnaces as vanilla's data says it.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;

use serde::Deserialize;

#[derive(Deserialize)]
struct Header {
    r#type: String,
}

#[derive(Deserialize)]
struct Recipe {
    ingredient: Choices,
    result: Outcome,
    cookingtime: Option<u16>,
    experience: Option<f32>,
}

/// One item or tag, or a list of them.
#[derive(Deserialize)]
#[serde(untagged)]
enum Choices {
    One(String),
    Any(Vec<String>),
}

#[derive(Deserialize)]
struct Outcome {
    id: String,
    count: Option<u8>,
}

#[derive(Deserialize)]
struct TagFile {
    values: Vec<String>,
}

/// The kind of furnace, which cooks its own recipes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Furnace {
    /// `minecraft:furnace`.
    Furnace,
    /// `minecraft:blast_furnace`.
    Blast,
    /// `minecraft:smoker`.
    Smoker,
}

impl Furnace {
    /// The furnace of a block state name such as `minecraft:smoker[lit=false]`.
    #[must_use]
    pub fn of(state: &str) -> Option<Self> {
        match state.split('[').next()? {
            "minecraft:furnace" => Some(Self::Furnace),
            "minecraft:blast_furnace" => Some(Self::Blast),
            "minecraft:smoker" => Some(Self::Smoker),
            _ => None,
        }
    }

    /// The furnace that cooks recipes of this `type`, and their ticks when they say none.
    fn cooking(kind: &str) -> Option<(Self, u16)> {
        match kind {
            "minecraft:smelting" => Some((Self::Furnace, 200)),
            "minecraft:blasting" => Some((Self::Blast, 100)),
            "minecraft:smoking" => Some((Self::Smoker, 100)),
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
    /// By furnace and ingredient: an item, or a tag with its `#`.
    recipes: BTreeMap<(Furnace, String), Cooked>,
    tags: BTreeMap<String, BTreeSet<String>>,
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
        let choices = match recipe.ingredient {
            Choices::One(one) => alloc::vec![one],
            Choices::Any(any) => any,
        };
        for choice in choices {
            self.recipes.insert((furnace, choice), cooked.clone());
        }
        Ok(())
    }

    /// A tag, such as `#minecraft:logs`, that a recipe or a tag names and that has no items
    /// yet.
    #[must_use]
    pub fn missing_tag(&self) -> Option<&str> {
        let named = self.recipes.keys().map(|(_, choice)| choice);
        let nested = self.tags.values().flatten();
        named
            .chain(nested)
            .find(|c| c.starts_with('#') && !self.tags.contains_key(*c))
            .map(String::as_str)
    }

    /// Gives the tag `tag`, with its `#`, the values of its file of vanilla's data.
    ///
    /// # Errors
    ///
    /// The file is no tag.
    pub fn add_tag(&mut self, tag: &str, json: &[u8]) -> Result<(), crate::Error> {
        let file: TagFile = serde_json::from_slice(json)?;
        self.tags
            .insert(tag.into(), file.values.into_iter().collect());
        Ok(())
    }

    fn holds(&self, choice: &str, item: &str) -> bool {
        choice == item
            || self
                .tags
                .get(choice)
                .is_some_and(|tag| tag.iter().any(|value| self.holds(value, item)))
    }

    /// What `item` becomes in `furnace`.
    #[must_use]
    pub fn cook(&self, furnace: Furnace, item: &str) -> Option<&Cooked> {
        self.recipes
            .iter()
            .find(|((at, choice), _)| *at == furnace && self.holds(choice, item))
            .map(|(_, cooked)| cooked)
    }
}
