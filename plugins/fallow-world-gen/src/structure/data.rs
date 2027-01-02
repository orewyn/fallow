//! Structure sets, structures and biome tags, read once from the extracted data.

use crate::fs::{Path, PathBuf};
use alloc::borrow::ToOwned as _;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use serde::de::DeserializeOwned;
use serde_json::Value;

use super::json::{full_id, int, list, path, text};
use super::placement::Placement;
use crate::data::DataError;
use crate::features::{Tags, library_of};

/// How a structure shapes the terrain around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adaptation {
    /// Not at all.
    None,
    /// `bury`.
    Bury,
    /// `beard_thin`.
    BeardThin,
    /// `beard_box`.
    BeardBox,
    /// `encapsulate`.
    Encapsulate,
}

/// One structure of the worldgen data.
#[derive(Clone, Debug)]
pub struct StructureDef {
    /// The ID, such as `minecraft:village_plains`.
    pub id: String,
    /// The structure type, without namespace, such as `jigsaw`.
    pub kind: String,
    /// The biomes it can start in.
    pub biomes: BTreeSet<String>,
    /// Its terrain adaptation.
    pub adaptation: Adaptation,
    /// The generation step that places it, as the decoration steps are numbered.
    pub step: usize,
    /// Its place among the structures of its step, in the order of their IDs.
    pub step_index: usize,
    /// The whole JSON, for the type specific keys.
    pub json: Value,
}

/// One structure set: its placement and its weighted structures.
#[derive(Clone, Debug)]
pub struct StructureSet {
    /// The ID, such as `minecraft:villages`.
    pub id: String,
    /// Where the set may start.
    pub placement: Placement,
    /// Indices into [`Catalog::structures`], with their weights.
    pub structures: Vec<(usize, i32)>,
}

/// Every structure set and structure of the data.
#[derive(Debug)]
pub struct Catalog {
    /// The structures.
    pub structures: Vec<StructureDef>,
    /// The sets, in the order of their IDs.
    pub sets: Vec<StructureSet>,
    /// `data/vanilla/<version>/data/minecraft`.
    pub root: PathBuf,
    /// The biome tags, with what the data packs add.
    pub(crate) biomes: Arc<Tags>,
}

/// Reads and parses a JSON file.
pub(super) fn read_json<T: DeserializeOwned>(file: &Path) -> Result<T, DataError> {
    let text = crate::fs::read_to_string(file).map_err(|cause| DataError::Read {
        path: file.to_owned(),
        cause,
    })?;
    serde_json::from_str(&text).map_err(|source| DataError::Parse {
        path: file.to_owned(),
        source,
    })
}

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

fn structure(root: &Path, tags: &Tags, id: &str) -> Result<StructureDef, DataError> {
    let json: Value = read_json(&root.join(format!("worldgen/structure/{}.json", path(id))))?;
    let adaptation = match json["terrain_adaptation"].as_str() {
        None | Some("none") => Adaptation::None,
        Some("bury") => Adaptation::Bury,
        Some("beard_thin") => Adaptation::BeardThin,
        Some("beard_box") => Adaptation::BeardBox,
        Some("encapsulate") => Adaptation::Encapsulate,
        Some(other) => {
            return Err(DataError::invalid(format!(
                "{id}: terrain adaptation {other}"
            )));
        }
    };
    Ok(StructureDef {
        id: id.to_owned(),
        kind: path(text(&json, "type", id)?).to_owned(),
        biomes: biome_set(tags, &json["biomes"])?,
        adaptation,
        step: step(&json, id)?,
        step_index: 0,
        json,
    })
}

/// The names of the decoration steps, in order.
const STEPS: [&str; 11] = [
    "raw_generation",
    "lakes",
    "local_modifications",
    "underground_structures",
    "surface_structures",
    "strongholds",
    "underground_ores",
    "underground_decoration",
    "fluid_springs",
    "vegetal_decoration",
    "top_layer_modification",
];

fn step(json: &Value, id: &str) -> Result<usize, DataError> {
    let name = text(json, "step", id)?;
    STEPS
        .iter()
        .position(|s| *s == name)
        .ok_or_else(|| DataError::invalid(format!("{id}: generation step {name}")))
}

/// Numbers the structures of each step by their IDs, over every structure of the data:
/// vanilla counts them all, whether or not a set places them.
fn number_steps(root: &Path, structures: &mut [StructureDef]) -> Result<(), DataError> {
    let mut seen = [0_usize; STEPS.len()];
    for name in names(&root.join("worldgen/structure"))? {
        let file = root.join(format!("worldgen/structure/{name}.json"));
        let at = step(&read_json(&file)?, &name)?;
        let id = full_id(&name);
        if let Some(def) = structures.iter_mut().find(|s| s.id == id) {
            def.step_index = seen[at];
        }
        seen[at] += 1;
    }
    Ok(())
}

/// The file stems of the JSON files in `dir`, sorted.
fn names(dir: &Path) -> Result<Vec<String>, DataError> {
    let files = crate::fs::read_dir(dir).map_err(|cause| DataError::Read {
        path: dir.to_owned(),
        cause,
    })?;
    let mut out: Vec<String> = files.iter().map(|f| f.file_stem().to_owned()).collect();
    out.sort();
    Ok(out)
}

impl Catalog {
    /// Loads the catalog of the extracted data in `vanilla_dir` (`data/vanilla/<version>`).
    ///
    /// # Errors
    /// When the data is missing or malformed.
    pub fn load(vanilla_dir: &Path) -> Result<Self, DataError> {
        let root = vanilla_dir.join("data/minecraft");
        // The library that the generators hold has the tags of the data packs.
        let biomes = Arc::clone(&library_of(vanilla_dir)?.shared.biomes);
        let mut structures: Vec<StructureDef> = Vec::new();
        let mut index = BTreeMap::new();
        let mut sets = Vec::new();
        for name in names(&root.join("worldgen/structure_set"))? {
            let json = read_json(&root.join(format!("worldgen/structure_set/{name}.json")))?;
            let mut entries = Vec::new();
            for entry in list(&json, "structures", &name)? {
                let id = full_id(text(entry, "structure", &name)?);
                let at = if let Some(&at) = index.get(&id) {
                    at
                } else {
                    structures.push(structure(&root, &biomes, &id)?);
                    index.insert(id, structures.len() - 1);
                    structures.len() - 1
                };
                entries.push((at, int(entry, "weight", &name)?));
            }
            sets.push(StructureSet {
                id: full_id(&name),
                placement: Placement::parse(&biomes, &json["placement"], &name)?,
                structures: entries,
            });
        }
        number_steps(&root, &mut structures)?;
        Ok(Self {
            structures,
            sets,
            root,
            biomes,
        })
    }

    /// The set with this ID.
    #[must_use]
    pub fn set(&self, id: &str) -> Option<usize> {
        self.sets.iter().position(|s| s.id == id)
    }

    /// The structure with this ID.
    #[must_use]
    pub fn structure(&self, id: &str) -> Option<usize> {
        self.structures.iter().position(|s| s.id == id)
    }
}
