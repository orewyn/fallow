//! The ore vein rule, read from a `material_rule` JSON file.

use crate::math::java;
use serde_json::{Map, Value};

use super::{OreVeinRule, block};
use crate::data::DataError;
use crate::density::compile;
use crate::state::RandomState;
use crate::terrain::Block;

/// [`block`], but that empty `Properties` add no `[]` to a name.
fn block_state(v: &Value) -> Option<Block> {
    if v["Properties"].as_object().is_some_and(Map::is_empty) {
        return v["Name"].as_str().map(Block::new);
    }
    block(v).ok()
}

impl OreVeinRule {
    /// Reads an `ore_vein` rule.
    ///
    /// # Errors
    /// When a field is missing or a density function cannot be compiled.
    pub fn from_json(state: &RandomState, json: &Value) -> Result<Self, DataError> {
        let bad = |key: &str| DataError::invalid(format!("ore_vein: bad `{key}`"));
        let block = |key: &str| json.get(key).and_then(block_state).ok_or_else(|| bad(key));
        let function = |key: &str| compile(state, json.get(key).ok_or_else(|| bad(key))?);
        let chance = json
            .get("raw_ore_chance")
            .and_then(Value::as_f64)
            .ok_or_else(|| bad("raw_ore_chance"))?;
        Ok(Self {
            ore_block: block("ore_block")?,
            raw_ore_block: block("raw_ore_block")?,
            filler_block: block("filler_block")?,
            raw_ore_chance: java::d2f(chance),
            density: function("density")?,
            richness: function("richness")?,
            filler_gap: function("filler_gap")?,
            random: state.random_factory("minecraft:ore"),
        })
    }
}
