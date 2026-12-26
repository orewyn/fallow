//! The tests of a check run, and the tools that they need. A plugin is tested
//! with `cargo orewyn test`, which builds its package and then runs its tests;
//! the other crates are tested with nextest.

use std::path::Path;
use std::process::Command;

use anyhow::{Result, ensure};

use super::affected::Selection;
use super::shard::Shard;
use super::{cargo, changed_tests, every_test};
use crate::sdk::vanilla_data;
use crate::workspace::Member;

/// Fails before any building, with the fix, when a tool is missing.
pub(super) fn tools_installed() -> Result<()> {
    ensure!(
        has_subcommand(&["nextest", "--version"]),
        "the tests need cargo-nextest: run `cargo install cargo-nextest --locked` once, or \
         unpack https://get.nexte.st/latest/linux (or /mac) into ~/.cargo/bin"
    );
    // `cargo orewyn` alone prints its usage and fails, so look for it in the list.
    // GitHub Actions sets `CARGO_TERM_COLOR=always`, which would colour the names.
    let list = Command::new(env!("CARGO"))
        .args(["--color", "never", "--list"])
        .output()?;
    ensure!(
        String::from_utf8_lossy(&list.stdout)
            .lines()
            .any(|line| line.split_whitespace().next() == Some("orewyn")),
        "the tests need cargo-orewyn: run `cargo install --git \
         https://github.com/orewyn/orewyn orewyn --bin cargo-orewyn \
         --no-default-features --features cargo-orewyn --locked` once"
    );
    Ok(())
}

fn has_subcommand(args: &[&str]) -> bool {
    Command::new(env!("CARGO"))
        .args(args)
        .output()
        .is_ok_and(|o| o.status.success())
}

/// After a change, a plugin whose `src/` or `tests/` changed runs its tests. The crates
/// that are no plugin are quick, so the first shard takes them all.
pub(super) fn run(root: &Path, scope: &Selection, shard: Shard) -> Result<()> {
    let (plugins, others): (Vec<&Member>, Vec<&Member>) = scope
        .lint
        .iter()
        .copied()
        .partition(|m| root.join(&m.dir).join("orewyn.toml").exists());
    let mut tests = scope.tests.clone();
    // ponytail: `cargo orewyn test` takes no filter, so a changed plugin runs
    // all of its own tests; pass the filters on once it does.
    let changed: Vec<&Member> = plugins
        .iter()
        .copied()
        .filter(|m| {
            tests
                .as_ref()
                .is_none_or(|t| t.packages().contains(m.name.as_str()))
        })
        .enumerate()
        .filter(|(index, _)| shard.holds(*index))
        .map(|(_, plugin)| plugin)
        .collect();
    if !changed.is_empty() {
        vanilla_data(root)?;
        // A test may load another package of the workspace beside its own.
        cargo(root, "every plugin package", &["orewyn", "build"])?;
    }
    for plugin in changed {
        cargo(&root.join(&plugin.dir), "plugin tests", &["orewyn", "test"])?;
    }
    if !shard.holds(0) {
        return Ok(());
    }
    match &mut tests {
        Some(tests) => {
            for plugin in plugins {
                tests.without(&plugin.name);
            }
            changed_tests(root, tests)
        }
        None => every_test(root, &others),
    }
}
