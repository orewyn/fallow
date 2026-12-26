//! The tests of a check run, and the tools that they need. A plugin is tested
//! with `cargo orewyn test`, which builds its package and then runs its tests;
//! the other crates are tested with nextest.
//!
//! The test harness of the SDK reads Minecraft's data from the SDK's own
//! checkout, where git does not have it, so it is extracted there first.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

use super::affected::Selection;
use super::{cargo, changed_tests, every_test};
use crate::workspace::Member;

/// Fails before any building, with the fix, when a tool is missing.
pub(super) fn tools_installed() -> Result<()> {
    ensure!(
        has_subcommand(&["nextest", "--version"]),
        "the tests need cargo-nextest: run `cargo install cargo-nextest --locked` once, or \
         unpack https://get.nexte.st/latest/linux (or /mac) into ~/.cargo/bin"
    );
    // `cargo orewyn` alone prints its usage and fails, so look for it in the list.
    let list = Command::new(env!("CARGO")).arg("--list").output()?;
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

/// After a change, a plugin whose `src/` or `tests/` changed runs its tests.
pub(super) fn run(root: &Path, scope: &Selection) -> Result<()> {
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
        .collect();
    if !changed.is_empty() {
        vanilla_data(root)?;
        // A test may load another package of the workspace beside its own.
        cargo(root, "every plugin package", &["orewyn", "build"])?;
    }
    for plugin in changed {
        cargo(&root.join(&plugin.dir), "plugin tests", &["orewyn", "test"])?;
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

/// Extracts `data/vanilla/` into the SDK's checkout when it has none. It needs
/// Java 25 or newer (`$JAVA` picks the binary) and the network.
fn vanilla_data(root: &Path) -> Result<()> {
    let sdk = sdk_checkout(root)?;
    let extracted = fs::read_dir(sdk.join("data/vanilla"))
        .is_ok_and(|entries| entries.flatten().any(|e| e.path().is_dir()));
    if !extracted {
        cargo(
            &sdk,
            "vanilla data of the SDK (once for each SDK commit)",
            &["xtask", "extract-data"],
        )?;
    }
    link_data(root, &sdk)
}

/// Gives the tests of a library, which read `data/` of this checkout, the data of the SDK.
/// The link is made again, so that it follows the SDK.
fn link_data(root: &Path, sdk: &Path) -> Result<()> {
    let link = root.join("data");
    if link.is_symlink() {
        fs::remove_file(&link)?;
    } else if link.exists() {
        return Ok(());
    }
    std::os::unix::fs::symlink(sdk.join("data"), link).context("linking data/")
}

/// The root of the orewyn/orewyn checkout that `orewyn-sdk` comes from.
fn sdk_checkout(root: &Path) -> Result<PathBuf> {
    let output = Command::new(env!("CARGO"))
        .current_dir(root)
        .args(["metadata", "--format-version", "1"])
        .output()
        .context("running cargo metadata")?;
    ensure!(output.status.success(), "cargo metadata failed");
    let metadata: Value = serde_json::from_slice(&output.stdout)?;
    let manifest = metadata
        .get("packages")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|p| p.get("name").and_then(Value::as_str) == Some("orewyn-sdk"))
        .and_then(|p| p.get("manifest_path")?.as_str())
        .context("no crate depends on orewyn-sdk")?;
    Path::new(manifest)
        .ancestors()
        .nth(3)
        .map(Path::to_path_buf)
        .context("orewyn-sdk is not in a crates/ folder")
}
