//! What vanilla's data says of one enchantment, and how an item takes it.

use alloc::collections::BTreeMap;
use alloc::format;

use fallow_enchantments::{Rules, compatible};
use fallow_tags::Tags;
use orewyn::items::Item as Stack;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;
use orewyn::vanilla_data;

/// The component that holds the enchantments of an item.
const ENCHANTMENTS: &str = "minecraft:enchantments";

/// One enchantment of vanilla's data with the tags that it names.
#[derive(Debug)]
pub(super) struct Enchantment {
    id: String,
    pub(super) rules: Rules,
    enchantments: Tags,
    items: Tags,
}

/// The rules of the enchantment `id`.
fn read(id: &str) -> Result<Rules, Error> {
    let unknown = || Error::from(format!("Unknown enchantment '{id}'"));
    let name = id.strip_prefix("minecraft:").ok_or_else(unknown)?;
    let path = format!("data/minecraft/enchantment/{name}.json");
    let file = vanilla_data::read(&path).map_err(|_| unknown())?;
    serde_json::from_slice(&file).map_err(|e| Error::from(format!("{path}: {e}")))
}

/// Reads the tags of `registry` that `named` or a tag of them names.
fn fill(tags: &mut Tags, registry: &str, named: &[&str]) -> Result<(), Error> {
    while let Some(tag) = tags.missing(named.iter().copied()).map(String::from) {
        let name = tag.trim_start_matches("#minecraft:");
        let path = format!("data/minecraft/tags/{registry}/{name}.json");
        let file = vanilla_data::read(&path)?;
        tags.add(&tag, &file)
            .map_err(|e| Error::from(format!("{path}: {e}")))?;
    }
    Ok(())
}

impl Enchantment {
    pub(super) fn load(id: &str) -> Result<Self, Error> {
        let rules = read(id)?;
        let mut enchantments = Tags::default();
        let named: Vec<_> = rules.exclusive_set.iter().collect();
        fill(&mut enchantments, "enchantment", &named)?;
        let mut items = Tags::default();
        let named: Vec<_> = rules.supported_items.iter().collect();
        fill(&mut items, "item", &named)?;
        Ok(Self {
            id: id.into(),
            rules,
            enchantments,
            items,
        })
    }

    /// `Sharpness III`, which the client translates.
    pub(super) fn name(&self, level: u32) -> Text {
        let key = self.id.replace([':', '/'], ".");
        let name = Text::translate(format!("enchantment.{key}"), []);
        if level == 1 && self.rules.max_level == 1 {
            return name;
        }
        let level = Text::translate(format!("enchantment.level.{level}"), []);
        name.then(Text::plain(" ")).then(level)
    }

    /// Whether the item can have the enchantment beside those that it has.
    fn fits(&self, item: &str, has: &BTreeMap<String, Tag>) -> Result<bool, Error> {
        if !self
            .items
            .any_holds(self.rules.supported_items.iter(), item)
        {
            return Ok(false);
        }
        for other in has.keys() {
            // One of a data pack has no file here, so only this one's exclusive set counts.
            let Ok(rules) = read(other) else {
                if self.rules.excludes(&self.enchantments, other) {
                    return Ok(false);
                }
                continue;
            };
            let mut tags = Tags::default();
            let named = rules.exclusive_set.iter();
            let named: Vec<_> = named.chain(self.rules.exclusive_set.iter()).collect();
            fill(&mut tags, "enchantment", &named)?;
            if !compatible(&tags, (&self.id, &self.rules), (other, &rules)) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// The item with the enchantment at `level`, or `None` when it cannot have it.
    pub(super) fn put_on(&self, item: &Stack, level: u32) -> Result<Option<Stack>, Error> {
        let mut has = match item.get(ENCHANTMENTS) {
            Some(Tag::Compound(has)) => has.clone(),
            _ => BTreeMap::new(),
        };
        if !self.fits(item.id(), &has)? {
            return Ok(None);
        }
        if level == 0 {
            return Ok(Some(item.clone()));
        }
        let level = i32::try_from(level).unwrap_or(i32::MAX);
        has.insert(self.id.clone(), Tag::Int(level));
        let item = item.clone();
        Ok(Some(item.component(ENCHANTMENTS, Tag::Compound(has))))
    }
}
