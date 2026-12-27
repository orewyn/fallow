//! What the stations read of the default components of an item, from vanilla's
//! `reports/items`.

use alloc::string::String;

use serde::Deserialize;

use crate::tags::Names;

#[derive(Deserialize)]
struct File {
    components: Components,
}

#[derive(Deserialize)]
struct Components {
    #[serde(rename = "minecraft:enchantable")]
    enchantable: Option<Enchantable>,
    #[serde(rename = "minecraft:max_damage", default)]
    max_damage: u32,
    #[serde(rename = "minecraft:max_stack_size", default)]
    max_stack: u8,
    #[serde(rename = "minecraft:repairable")]
    repairable: Option<Repairable>,
    #[serde(rename = "minecraft:provides_trim_material")]
    trim_material: Option<String>,
}

#[derive(Deserialize)]
struct Enchantable {
    value: i32,
}

#[derive(Deserialize)]
struct Repairable {
    #[serde(default)]
    items: Names,
}

#[derive(Debug, Default)]
pub(crate) struct Report {
    /// `None` for an item that no table enchants.
    pub(crate) enchantability: Option<i32>,
    /// 0 for an item that takes no damage.
    pub(crate) max_damage: u32,
    /// The most that one stack holds.
    pub(crate) max_stack: u8,
    /// The items and tags that repair it.
    pub(crate) repairable: Names,
    /// The material that it gives a trim.
    pub(crate) trim_material: Option<String>,
}

impl Report {
    pub(crate) fn read(json: &[u8]) -> Result<Self, crate::Error> {
        let file: File = serde_json::from_slice(json)?;
        let components = file.components;
        Ok(Self {
            enchantability: components.enchantable.map(|e| e.value),
            max_damage: components.max_damage,
            max_stack: components.max_stack,
            repairable: components.repairable.map(|r| r.items).unwrap_or_default(),
            trim_material: components.trim_material,
        })
    }
}
