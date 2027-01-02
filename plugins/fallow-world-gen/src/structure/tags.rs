//! The tags of biomes and structures that the structure data names.

use alloc::collections::BTreeSet;
use alloc::string::String;

use serde_json::Value;

use super::data::read_json;
use super::json::{full_id, list, path};
use crate::data::DataError;
use crate::features::Tags;
use crate::fs::Path;

/// The members of a biome tag.
pub(crate) fn biome_tag<'a>(tags: &'a Tags, tag: &str) -> Result<&'a BTreeSet<String>, DataError> {
    tags.get(tag)
        .ok_or_else(|| DataError::invalid(format!("there is no biome tag {tag}")))
}

/// The members of a tag of a worldgen registry (`structure`), with nested tags expanded.
pub(crate) fn registry_tag(
    root: &Path,
    registry: &str,
    tag: &str,
) -> Result<BTreeSet<String>, DataError> {
    let name = path(tag.trim_start_matches('#'));
    let json = read_json(&root.join(format!("tags/worldgen/{registry}/{name}.json")))?;
    let mut out = BTreeSet::new();
    for value in list(&json, "values", tag)? {
        let id = value.as_str().or_else(|| value["id"].as_str());
        match id {
            Some(nested) if nested.starts_with('#') => {
                out.extend(registry_tag(root, registry, nested)?);
            }
            Some(one) => {
                out.insert(full_id(one));
            }
            None => return Err(DataError::invalid(format!("tag {tag}: bad value"))),
        }
    }
    Ok(out)
}

/// A set of biomes: a tag, one biome or a list.
pub(super) fn biome_set(tags: &Tags, v: &Value) -> Result<BTreeSet<String>, DataError> {
    match v {
        Value::String(tag) if tag.starts_with('#') => biome_tag(tags, tag).cloned(),
        Value::String(one) => Ok(BTreeSet::from([full_id(one)])),
        Value::Array(many) => Ok(many.iter().filter_map(Value::as_str).map(full_id).collect()),
        _ => Err(DataError::invalid("bad biome set")),
    }
}
