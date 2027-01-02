//! The smithing table's recipes as vanilla's data says them: `smithing_transform`, where the
//! base becomes another item, and `smithing_trim`, where it gets a trim.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use orewyn::chunks::tag::{Compound, Tag};
use orewyn::items::Item;
use serde::Deserialize;

use crate::components::Components;
use crate::report::Report;
use fallow_tags::Tags;

use fallow_tags::Names;

const TRIM: &str = "minecraft:trim";
const PROVIDES: &str = "minecraft:provides_trim_material";

#[derive(Deserialize)]
struct Header {
    r#type: String,
}

#[derive(Debug, Deserialize)]
struct Recipe {
    template: Names,
    base: Names,
    addition: Names,
    /// Of a transform.
    result: Option<Outcome>,
    /// Of a trim.
    pattern: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Outcome {
    id: String,
    count: Option<u8>,
}

/// Smithing recipes, the item tags that they name and the trim materials of items. It makes
/// no host call.
///
/// Add every recipe, then the tags until [`missing_tag`](Self::missing_tag) is `None`, the
/// component types, and each addition before it is asked about.
///
/// ```
/// use fallow_crafting::Smithing;
/// use orewyn::items::Item;
///
/// let mut table = Smithing::default();
/// table.add("netherite_sword", br#"{"type": "minecraft:smithing_transform",
///     "template": "minecraft:netherite_upgrade_smithing_template",
///     "base": "minecraft:diamond_sword", "addition": "minecraft:netherite_ingot",
///     "result": {"id": "minecraft:netherite_sword"}}"#)?;
/// table.add_components(br#"{"minecraft:data_component_type":
///     {"entries": {"minecraft:enchantments": {}}}}"#)?;
/// let items = [
///     "minecraft:netherite_upgrade_smithing_template",
///     "minecraft:diamond_sword",
///     "minecraft:netherite_ingot",
/// ];
/// let made = table.smith(&items.map(|id| Some(Item::new(id))));
/// assert!(made.is_some_and(|item| item.is("netherite_sword")));
/// # Ok::<(), fallow_crafting::Error>(())
/// ```
#[derive(Debug, Default)]
pub struct Smithing {
    /// By name, the order in which they are tried.
    recipes: BTreeMap<String, Recipe>,
    tags: Tags,
    /// The trim material of each item that was added.
    materials: BTreeMap<String, Option<String>>,
    components: Components,
}

impl Smithing {
    /// Adds the recipe file `name` of vanilla's data. A recipe of no smithing table is left
    /// out.
    ///
    /// # Errors
    ///
    /// The file is no recipe.
    pub fn add(&mut self, name: &str, json: &[u8]) -> Result<(), crate::Error> {
        let header: Header = serde_json::from_slice(json)?;
        if header.r#type.starts_with("minecraft:smithing_") {
            self.recipes
                .insert(name.into(), serde_json::from_slice(json)?);
        }
        Ok(())
    }

    /// A tag that a recipe or a tag names and that has no items yet.
    #[must_use]
    pub fn missing_tag(&self) -> Option<&str> {
        let named = self.recipes.values().flat_map(|r| {
            let places = [&r.template, &r.base, &r.addition];
            places.into_iter().flat_map(Names::iter)
        });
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

    /// Adds the component types of the game from vanilla's `reports/registries.json`.
    ///
    /// # Errors
    ///
    /// The file is no registry report.
    pub fn add_components(&mut self, json: &[u8]) -> Result<(), crate::Error> {
        self.components = Components::read(json)?;
        Ok(())
    }

    /// Adds the item `id` from its file of vanilla's `reports/items`, for its trim material.
    ///
    /// # Errors
    ///
    /// The file is no item report.
    pub fn add_item(&mut self, id: &str, json: &[u8]) -> Result<(), crate::Error> {
        let report = Report::read(json)?;
        self.materials.insert(id.into(), report.trim_material);
        Ok(())
    }

    /// Whether [`add_item`](Self::add_item) was called for `id`.
    #[must_use]
    pub fn has_item(&self, id: &str) -> bool {
        self.materials.contains_key(id)
    }

    /// What the table makes of its template, base and addition, as a `#[orewyn::smith]`
    /// handler answers it.
    #[must_use]
    pub fn smith(&self, items: &[Option<Item>; 3]) -> Option<Item> {
        let [Some(template), Some(base), Some(addition)] = items else {
            return None;
        };
        let held = [template, base, addition].map(|item| self.tags.holding(item.id()));
        let fits = |r: &&Recipe| {
            let places = [&r.template, &r.base, &r.addition];
            places
                .iter()
                .zip(&held)
                .all(|(names, item)| item.any_holds(names.iter()))
        };
        self.recipes
            .values()
            .filter(fits)
            .find_map(|r| match (&r.result, &r.pattern) {
                (Some(result), _) => self.transform(result, base),
                (None, Some(pattern)) => self.trim(pattern, base, addition),
                (None, None) => None,
            })
    }

    /// The result with the base's damage and components.
    fn transform(&self, result: &Outcome, base: &Item) -> Option<Item> {
        let made = Item::new(&result.id)
            .count(result.count.unwrap_or(1))
            .damage(base.used_durability());
        self.components.carry(base, made, &[])
    }

    /// The base with a trim of `pattern` and the material of the addition. The trim that the
    /// base has already is no result.
    fn trim(&self, pattern: &str, base: &Item, addition: &Item) -> Option<Item> {
        if addition.get(&alloc::format!("!{PROVIDES}")).is_some() {
            return None;
        }
        let default = || {
            let material = self.materials.get(addition.id())?;
            material.clone().map(Tag::String)
        };
        let material = addition.get(PROVIDES).cloned().or_else(default)?;
        let pattern = Tag::String(pattern.into());
        if let Some(Tag::Compound(old)) = base.get(TRIM)
            && old.get("material") == Some(&material)
            && old.get("pattern") == Some(&pattern)
        {
            return None;
        }
        let trim = Compound::from([("material".into(), material), ("pattern".into(), pattern)]);
        Some(base.clone().count(1).component(TRIM, Tag::Compound(trim)))
    }
}
