//! The Rust files of the repository, read once for every check that looks into
//! code.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};

/// One Rust file.
pub(super) struct Source {
    /// Its path, relative to the root.
    pub(super) path: String,
    pub(super) text: String,
}

impl Source {
    /// Whether a person wrote it: a folder named `generated` holds the others.
    pub(super) fn is_hand_written(&self) -> bool {
        !self.path.split('/').any(|part| part == "generated")
    }

    /// Whether it is a test or a bench.
    pub(super) fn is_test(&self) -> bool {
        self.path.contains("/tests/")
            || self.path.contains("/benches/")
            || self.path.ends_with("tests.rs")
    }
}

/// Reads the files that git tracks and the new ones it does not ignore, in
/// path order.
pub(super) fn read(root: &Path) -> Result<Vec<Source>> {
    let out = Command::new("git")
        .current_dir(root)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .args(["--", "*.rs"])
        .output()
        .context("git ls-files")?;
    ensure!(out.status.success(), "git ls-files failed");
    let mut paths: Vec<&str> = std::str::from_utf8(&out.stdout)?
        .split('\0')
        .filter(|p| !p.is_empty())
        .collect();
    paths.sort_unstable();
    paths
        .into_iter()
        // A file that is deleted but not yet staged is still listed.
        .filter(|path| root.join(path).is_file())
        .map(|path| {
            let text =
                fs::read_to_string(root.join(path)).with_context(|| format!("reading {path}"))?;
            Ok(Source {
                path: path.to_owned(),
                text,
            })
        })
        .collect()
}
