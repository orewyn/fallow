//! The extracted data that the tests read.

#![allow(clippy::panic, clippy::unwrap_used, reason = "a test fails loudly")]

use std::path::PathBuf;

/// The extracted data of the run. `cargo orewyn test` names it only when the SDK's own
/// checkout has none; else it is this repository's `data`.
pub(crate) fn data() -> PathBuf {
    let own = || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla");
    let root = std::env::var_os("OREWYN_DATA_DIR").map_or_else(own, PathBuf::from);
    let versions = std::fs::read_dir(&root).into_iter().flatten().flatten();
    let found = versions.map(|v| v.path()).find(|v| v.join("data").is_dir());
    found.unwrap_or_else(|| root.join("no-vanilla-data"))
}

pub(crate) fn read(path: &str) -> Vec<u8> {
    let path = data().join(path);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The files of a folder of the data, by name.
pub(crate) fn files(folder: &str) -> Vec<String> {
    let path = data().join(folder);
    let entries = std::fs::read_dir(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The number of an item with its namespace, which the inventory observations show.
pub(crate) fn item_id(item: &str) -> i32 {
    let registries: serde_json::Value =
        serde_json::from_slice(&read("reports/registries.json")).unwrap();
    let entry = &registries["minecraft:item"]["entries"][item];
    let id = entry["protocol_id"].as_i64();
    id.and_then(|id| i32::try_from(id).ok())
        .unwrap_or_else(|| panic!("no item {item}"))
}
