//! The worldgen data of `data/vanilla/<version>/`: noise parameters, density functions
//! and noise settings, read as JSON.

use crate::fs::{Path, PathBuf};
use crate::sync::Mutex;
use alloc::borrow::ToOwned as _;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::convert::Infallible;

use orewyn::chunks::behaviour::DataPacks;
use serde_json::Value;

use crate::shared::Shared;

/// Why worldgen data could not be read or understood.
#[derive(Debug, thiserror::Error)]
pub enum DataError {
    /// A file could not be read.
    #[error("cannot read {path}: {cause}")]
    Read {
        /// The file.
        path: PathBuf,
        /// The cause.
        cause: String,
    },
    /// There is no such file.
    #[error("there is no {path}")]
    Missing {
        /// The file.
        path: PathBuf,
    },
    /// A file is not JSON.
    #[error("{path} is not valid JSON: {source}")]
    Parse {
        /// The file.
        path: PathBuf,
        /// The cause.
        source: serde_json::Error,
    },
    /// A value has the wrong shape.
    #[error("{what}")]
    Invalid {
        /// What is wrong, with where.
        what: String,
    },
}

impl DataError {
    /// A shape error.
    pub fn invalid(what: impl Into<String>) -> Self {
        Self::Invalid { what: what.into() }
    }
}

/// The files of one folder that were read so far.
type Files = Mutex<BTreeMap<PathBuf, Arc<Value>>>;

/// The files of every folder in use, so that the generators of all workers read and keep each
/// file once ([ADR 0266](https://github.com/orewyn/orewyn/blob/main/docs/adr/0266-tables-are-shared-and-chunks-are-packed.md)).
static OPEN: Shared<PathBuf, Files> = Shared::new();

fn read_json(path: PathBuf) -> Result<Value, DataError> {
    if !path.is_file() {
        return Err(DataError::Missing { path });
    }
    let text = crate::fs::read_to_string(&path).map_err(|cause| DataError::Read {
        path: path.clone(),
        cause,
    })?;
    serde_json::from_str(&text).map_err(|source| DataError::Parse { path, source })
}

/// The `data/minecraft/worldgen` folder of one vanilla version.
#[derive(Clone, Debug)]
pub struct WorldgenData {
    root: PathBuf,
    /// The files read so far, shared by everything that reads this folder.
    read: Arc<Files>,
    /// The data packs that win over the folder, where pools and templates may come from them.
    packs: Option<Arc<dyn DataPacks>>,
}

/// The name of `id` in the vanilla data: `None` for another namespace, and for a name that
/// could leave its folder.
pub(crate) fn vanilla_name(id: &str) -> Option<&str> {
    let name = id.strip_prefix("minecraft:").unwrap_or(id);
    let inside = |part: &str| !matches!(part, "" | "." | "..") && !part.contains([':', '\\']);
    name.split('/').all(inside).then_some(name)
}

/// Where `dir` holds the file of `id`.
fn file(dir: &Path, id: &str) -> Result<PathBuf, DataError> {
    let Some(name) = vanilla_name(id) else {
        return Err(DataError::Missing {
            path: dir.to_owned(),
        });
    };
    Ok(dir.join(format!("{name}.json")))
}

/// The JSON of `id` in the data packs; `None` where none has it.
pub(crate) fn packed(
    packs: Option<&Arc<dyn DataPacks>>,
    kind: &str,
    id: &str,
) -> Option<Result<Value, DataError>> {
    let found = packs?.read(kind, id)?;
    let what = |e: &dyn alloc::fmt::Display| DataError::invalid(format!("data pack {id}: {e}"));
    Some(
        found
            .map_err(|e| what(&e))
            .and_then(|text| serde_json::from_str(&text).map_err(|e| what(&e))),
    )
}

impl WorldgenData {
    /// The data under `vanilla_dir`, which is `data/vanilla/<version>`.
    #[must_use]
    pub fn new(vanilla_dir: &Path) -> Self {
        let root = vanilla_dir.join("data/minecraft/worldgen");
        let read = match OPEN.get(&root, || Ok::<_, Infallible>(Files::default())) {
            Ok(files) => files,
            Err(never) => match never {},
        };
        Self {
            root,
            read,
            packs: None,
        }
    }

    /// The same data, with the processor lists and templates of `packs` in front.
    #[must_use]
    pub fn with_packs(mut self, packs: Arc<dyn DataPacks>) -> Self {
        self.packs = Some(packs);
        self
    }

    /// The JSON of `registry/<name>.json`, shared with every other reader; `id` may start with
    /// `minecraft:`.
    ///
    /// # Errors
    /// When the file is missing or is not JSON.
    pub fn read(&self, registry: &str, id: &str) -> Result<Arc<Value>, DataError> {
        if registry == "processor_list"
            && let Some(found) = packed(self.packs.as_ref(), "worldgen/processor_list", id)
        {
            return found.map(Arc::new);
        }
        self.json(&self.root.join(registry), id)
    }

    /// The structure template `id`, which sits beside the `worldgen` directory. Its JSON is
    /// large and is not kept: the caller keeps what it parses from it.
    ///
    /// # Errors
    /// When the file is missing or is not JSON.
    pub fn structure(&self, id: &str) -> Result<Value, DataError> {
        if let Some(found) = packed(self.packs.as_ref(), "structure", id) {
            return found;
        }
        read_json(file(&self.root.with_file_name("structure"), id)?)
    }

    fn json(&self, dir: &Path, id: &str) -> Result<Arc<Value>, DataError> {
        let path = file(dir, id)?;
        let cache = || self.read.lock();
        if let Some(json) = cache().get(&path) {
            return Ok(Arc::clone(json));
        }
        let json = Arc::new(read_json(path.clone())?);
        cache().insert(path, Arc::clone(&json));
        Ok(json)
    }
}

impl WorldgenData {
    /// The path of the `data/vanilla/<version>/reports/biome_parameters/<preset>.json` report
    /// that sits beside the worldgen data.
    pub(crate) fn biome_parameters(vanilla_dir: &Path, preset: &str) -> PathBuf {
        vanilla_dir.join(format!("reports/biome_parameters/{preset}.json"))
    }
}

/// The IDs of a holder set of the data: one ID, or a list of them.
pub(crate) fn ids(value: &Value) -> Vec<String> {
    match value {
        Value::Array(list) => list
            .iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect(),
        other => other.as_str().map(str::to_owned).into_iter().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::{WorldgenData, ids};
    use crate::fs::PathBuf;

    /// The library keeps the template that it parses. Keeping its JSON too took 200 MB in a
    /// large area, past the memory of the plugin.
    #[test]
    fn a_structure_template_is_not_kept_as_json() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla/26.4.1");
        let data = WorldgenData::new(&dir);
        let read = allocation_counter::measure(|| {
            drop(
                data.structure("minecraft:igloo/top")
                    .expect("no data/vanilla"),
            );
        });
        assert_eq!(read.bytes_current, 0, "{read:?}");
    }

    #[test]
    fn a_holder_set_is_one_id_or_a_list() {
        assert_eq!(ids(&serde_json::json!("a:b")), ["a:b"]);
        assert_eq!(ids(&serde_json::json!(["a:b", "c:d"])), ["a:b", "c:d"]);
        assert!(ids(&serde_json::Value::Null).is_empty());
    }
}
