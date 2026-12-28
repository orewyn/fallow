//! The extracted vanilla data that the tests of density and terrain read.

use crate::fs::{Path, PathBuf};

pub(crate) fn vanilla_dir() -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla/26.4.1");
    assert!(
        dir.exists(),
        "no vanilla data: run `cargo xtask extract-data`"
    );
    dir
}
