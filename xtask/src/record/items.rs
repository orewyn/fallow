//! The names of the items, which a player only sees as numbers.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde_json::Value;

pub(super) struct Names(BTreeMap<i64, String>);

impl Names {
    /// Reads the registry report that Mojang's data generator wrote into the checkout `sdk`.
    pub(super) fn read(sdk: &Path, version: &str) -> Result<Self> {
        let report = sdk.join(format!("data/vanilla/{version}/reports/registries.json"));
        let text = fs::read(&report).with_context(|| format!("reading {}", report.display()))?;
        let registries: Value = serde_json::from_slice(&text)?;
        let entries = registries["minecraft:item"]["entries"]
            .as_object()
            .context("no item registry")?;
        let names = entries
            .iter()
            .filter_map(|(name, e)| Some((e["protocol_id"].as_i64()?, name.clone())));
        Ok(Self(names.collect()))
    }

    pub(super) fn get(&self, id: i32) -> Result<&str> {
        let name = self.0.get(&id.into()).context("an unknown item")?;
        Ok(name)
    }
}
