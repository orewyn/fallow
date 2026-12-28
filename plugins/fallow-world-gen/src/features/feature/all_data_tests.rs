//! Every placed feature of the game's data parses, so a new type or provider cannot stay
//! unnoticed until a chunk reaches it.

use crate::fs::Path;
use alloc::sync::Arc;

use crate::data::WorldgenData;
use crate::features::library::Library;
use crate::features::region::Shared;

/// The one feature type of the data that is not supported yet.
const PENDING: &str = "void_start_platform";

#[test]
fn every_placed_feature_parses() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla/26.4.1");
    assert!(
        dir.exists(),
        "data/vanilla/26.4.1 is missing: run `cargo xtask extract-data`"
    );
    let shared = Arc::new(Shared::load(&dir).unwrap());
    let lib = Library::new(shared, WorldgenData::new(&dir));
    let root = dir.join("data/minecraft/worldgen/placed_feature");
    let mut failed = Vec::new();
    let mut folders = vec![root.clone()];
    while let Some(folder) = folders.pop() {
        for path in crate::fs::read_dir(folder).unwrap() {
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let name = path.as_str().strip_prefix(root.as_str()).unwrap();
            let name = name.trim_start_matches('/').strip_suffix(".json").unwrap();
            let name = format!("minecraft:{name}");
            if let Err(e) = lib.placed(&name) {
                failed.push(format!("{name}: {e}"));
            }
        }
    }
    failed.sort();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
    let unsupported = lib.unsupported.lock();
    let unknown: Vec<_> = unsupported.iter().filter(|t| *t != PENDING).collect();
    assert!(unknown.is_empty(), "not supported: {unknown:?}");
}
