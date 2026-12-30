//! The tests of a check run, and the tools that they need. A plugin is tested
//! with `cargo orewyn test`, which builds its package and then runs its tests;
//! the other crates are tested with nextest.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};

use super::affected::Selection;
use super::{cargo, every_test};
use crate::sdk::vanilla_data;
use crate::workspace::Member;

/// Fails before any building, with the fix, when a tool is missing.
pub(super) fn tools_installed(root: &Path) -> Result<()> {
    let nextest = Command::new(env!("CARGO"))
        .args(["nextest", "--version"])
        .output();
    ensure!(
        nextest.is_ok_and(|o| o.status.success()),
        "the tests need cargo-nextest: run `cargo install cargo-nextest --locked` once, or \
         unpack https://get.nexte.st/latest/linux (or /mac) into ~/.cargo/bin"
    );
    // `cargo orewyn` alone prints its usage and fails, so look for it in the list.
    // GitHub Actions sets `CARGO_TERM_COLOR=always`, which would colour the names.
    let list = Command::new(env!("CARGO"))
        .args(["--color", "never", "--list"])
        .output()?;
    if !String::from_utf8_lossy(&list.stdout)
        .lines()
        .any(|line| line.split_whitespace().next() == Some("orewyn"))
    {
        let lock = fs::read_to_string(root.join("Cargo.lock")).context("reading Cargo.lock")?;
        let rev = pinned_commit(&lock).context("Cargo.lock pins no Orewyn commit")?;
        bail!(
            "the tests need cargo-orewyn: run `cargo install --git \
             https://github.com/orewyn/orewyn --rev {rev} orewyn --bin cargo-orewyn \
             --no-default-features --features cargo-orewyn --locked` once"
        );
    }
    Ok(())
}

/// The commit of orewyn/orewyn that `Cargo.lock` pins, so that the tool matches the SDK.
fn pinned_commit(lock: &str) -> Option<&str> {
    lock.lines().find_map(|line| {
        line.strip_prefix("source = \"git+https://github.com/orewyn/orewyn")?
            .split_once('#')?
            .1
            .strip_suffix('"')
    })
}

/// Whether the package is a plugin, which `cargo orewyn` builds and tests.
pub(super) fn is_plugin(root: &Path, member: &Member) -> bool {
    root.join(&member.dir).join("orewyn.toml").exists()
}

/// Runs the whole test suite of each selected plugin and crate.
pub(super) fn run(root: &Path, scope: &Selection) -> Result<()> {
    let (plugins, others): (Vec<&Member>, Vec<&Member>) = scope
        .tests
        .iter()
        .map(|t| t.member)
        .partition(|m| is_plugin(root, m));
    if !plugins.is_empty() {
        vanilla_data(root)?;
        // A test may load another package of the workspace beside its own.
        cargo(root, "every plugin package", &["orewyn", "build"])?;
    }
    for plugin in plugins {
        cargo(&root.join(&plugin.dir), "plugin tests", &["orewyn", "test"])?;
    }
    every_test(root, &others)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hint_names_the_commit_that_the_lock_pins() {
        let lock = "source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
                    source = \"git+https://github.com/orewyn/orewyn#0123abc\"\n";
        assert_eq!(pinned_commit(lock), Some("0123abc"));
    }
}
