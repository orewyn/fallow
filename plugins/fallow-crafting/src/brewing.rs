//! Brewing as vanilla's data says it: a bottle and an ingredient make a potion.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use orewyn::chunks::Tag;
use orewyn::items::Item;
use serde::Deserialize;

/// The component that says which potion a bottle holds.
const CONTENTS: &str = "minecraft:potion_contents";

#[derive(Deserialize)]
struct Recipe {
    input: Input,
    reagent: Reagent,
    output: Output,
}

#[derive(Deserialize)]
struct Input {
    item: String,
    potion_contents: Potions,
}

#[derive(Deserialize)]
struct Potions {
    potions: String,
}

#[derive(Deserialize)]
struct Reagent {
    item: String,
}

#[derive(Deserialize)]
struct Output {
    id: String,
    components: Components,
}

#[derive(Deserialize)]
struct Components {
    #[serde(rename = "minecraft:potion_contents")]
    contents: Potion,
}

#[derive(Deserialize)]
struct Potion {
    potion: String,
}

/// The item of a bottle, its potion and the ingredient.
type Key = (String, String, String);

/// Brewing recipes.
#[derive(Debug, Default)]
pub struct Brewing(BTreeMap<Key, (String, String)>);

/// The potion that a stack holds.
fn potion_of(bottle: &Item) -> Option<&str> {
    match bottle.get(CONTENTS)? {
        Tag::Compound(contents) => match contents.get("potion")? {
            Tag::String(potion) => Some(potion),
            _ => None,
        },
        Tag::String(potion) => Some(potion),
        _ => None,
    }
}

impl Brewing {
    /// Adds the recipe of one file of vanilla's `recipe/brewing`.
    ///
    /// # Errors
    ///
    /// The file is no brewing recipe.
    pub fn add(&mut self, json: &[u8]) -> Result<(), crate::Error> {
        let Recipe {
            input,
            reagent,
            output,
        } = serde_json::from_slice(json)?;
        let key = (input.item, input.potion_contents.potions, reagent.item);
        self.0
            .insert(key, (output.id, output.components.contents.potion));
        Ok(())
    }

    /// Whether no recipe was added.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// What `bottle` becomes with `ingredient`; `None` when no recipe changes it.
    #[must_use]
    pub fn mix(&self, ingredient: &Item, bottle: &Item) -> Option<Item> {
        let key = (
            String::from(bottle.id()),
            String::from(potion_of(bottle)?),
            String::from(ingredient.id()),
        );
        let (id, potion) = self.0.get(&key)?;
        let contents = BTreeMap::from([("potion".into(), Tag::String(potion.clone()))]);
        Some(
            Item::new(id)
                .count(bottle.amount())
                .component(CONTENTS, Tag::Compound(contents)),
        )
    }

    /// What the three bottles become, `None` when the ingredient changes none.
    #[must_use]
    pub fn brew(
        &self,
        ingredient: &Item,
        bottles: &[Option<Item>; 3],
    ) -> Option<[Option<Item>; 3]> {
        let made: Vec<_> = bottles
            .iter()
            .map(|b| b.as_ref().and_then(|b| self.mix(ingredient, b)))
            .collect();
        let made: [Option<Item>; 3] = made.try_into().ok()?;
        made.iter().any(Option::is_some).then_some(made)
    }
}
