//! What a search asks instead of building starts.

use crate::fs::Path;
use alloc::sync::Arc;

use super::{Catalog, WorldStructures};
use crate::terrain::TerrainGenerator;

/// Both the noise step and the saved data ask what reaches a chunk: the second ask must not
/// scan the 289 chunks around it again.
#[test]
fn the_references_of_a_chunk_are_found_once() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla/26.4.1");
    let catalog = Arc::new(Catalog::load(&dir).expect("run `cargo xtask extract-data`"));
    let terrain = TerrainGenerator::new(&dir, 42).expect("terrain");
    let structures = WorldStructures::new(catalog);
    let ask = || {
        structures
            .references_shared(&terrain, (0, 0))
            .expect("references")
    };
    assert!(Arc::ptr_eq(&ask(), &ask()));
}
