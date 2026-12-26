//! Clippy. A plugin that provides a contract only compiles with the bindings that
//! `cargo orewyn build` writes for it, so those are built first and named to it.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};

use super::{cargo, packages};
use crate::workspace::Member;

pub(super) fn run(root: &Path, selected: &[&Member]) -> Result<()> {
    let (providers, others): (Vec<&Member>, Vec<&Member>) =
        selected.iter().copied().partition(|m| provides(root, m));
    if !others.is_empty() {
        clippy(root, &others, &[])?;
    }
    if providers.is_empty() {
        return Ok(());
    }
    cargo(root, "every plugin package", &["orewyn", "build"])?;
    for member in providers {
        let bindings = root.join("target/orewyn/bindings").join(&member.name);
        let env = [
            ("OREWYN_BINDINGS", bindings.display().to_string()),
            ("OREWYN_BASE_WORLD", base_world(root, member).to_owned()),
        ];
        clippy(root, &[member], &env)?;
    }
    Ok(())
}

/// Whether the manifest of the package provides a contract.
fn provides(root: &Path, member: &Member) -> bool {
    manifest_has(root, member, "[plugin.provides]")
}

/// The SDK world that `cargo orewyn build` picks for the package.
fn base_world(root: &Path, member: &Member) -> &'static str {
    if manifest_has(root, member, "[plugin.blocks]") {
        "block-plugin"
    } else {
        "world-plugin"
    }
}

fn manifest_has(root: &Path, member: &Member, table: &str) -> bool {
    fs::read_to_string(root.join(&member.dir).join("orewyn.toml"))
        .is_ok_and(|manifest| manifest.contains(table))
}

fn clippy(root: &Path, members: &[&Member], env: &[(&str, String)]) -> Result<()> {
    eprintln!("check: clippy");
    let status = Command::new(env!("CARGO"))
        .current_dir(root)
        .arg("clippy")
        .args(packages(members.iter().copied()))
        .args(["--all-targets", "--all-features", "--", "-D", "warnings"])
        .envs(env.iter().map(|(name, value)| (name, value)))
        .status()
        .context("running clippy")?;
    ensure!(status.success(), "check failed: clippy");
    Ok(())
}
