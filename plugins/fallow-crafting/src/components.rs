//! The component types of the game, to carry the components of one item over to another:
//! an [`Item`] neither lists nor removes its components.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use orewyn::items::Item;
use serde::Deserialize;

#[derive(Deserialize)]
struct Registries {
    #[serde(rename = "minecraft:data_component_type")]
    components: Registry,
}

#[derive(Deserialize)]
struct Registry {
    entries: BTreeMap<String, serde_json::Value>,
}

/// The names of the component types, from vanilla's `reports/registries.json`.
#[derive(Debug, Default)]
pub(crate) struct Components(Vec<String>);

impl Components {
    pub(crate) fn read(json: &[u8]) -> Result<Self, crate::Error> {
        let registries: Registries = serde_json::from_slice(json)?;
        Ok(Self(registries.components.entries.into_keys().collect()))
    }

    /// `into` with the changed components of `from`, but those `left_out`. A removed component,
    /// `!name`, stays removed. `None` before the types are read.
    pub(crate) fn carry(&self, from: &Item, mut into: Item, left_out: &[&str]) -> Option<Item> {
        for name in self
            .0
            .iter()
            .filter(|name| !left_out.contains(&name.as_str()))
        {
            for key in [name.clone(), alloc::format!("!{name}")] {
                if let Some(value) = from.get(&key) {
                    into = into.component(&key, value.clone());
                }
            }
        }
        (!self.0.is_empty()).then_some(into)
    }
}
