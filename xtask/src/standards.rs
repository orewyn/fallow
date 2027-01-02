//! The coding standards that clippy cannot see. Each rule of
//! `docs/design/coding-standards.md` names the check that enforces it; the
//! checks that are not a lint live here.

mod adr;
mod complexity;
mod copies;
mod deps;
mod file_length;
mod lints;
mod parts;
mod permissions;
mod sources;
mod speed;
mod test_layout;
mod ticks;
mod unused;

pub(crate) use parts::write_manifest;
pub(crate) use permissions::write as write_permissions;

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use toml::Table;

use crate::workspace::Member;

/// Runs every standards check and reports all problems at once.
pub(crate) fn check(root: &Path, members: &[Member]) -> Result<()> {
    eprintln!(
        "check: coding standards (lint inheritance, workspace dependencies, file length, function \
         complexity, copied code, unused code, test layout, ADR numbers, parts, \
         permissions, sleeping ticks, speed of the build and of the test builds)"
    );
    let mut problems = Vec::new();
    let sources = sources::read(root)?;
    let words = unused::words(&sources);
    let mut manifests = Vec::new();
    for member in members {
        let dir = root.join(&member.dir);
        let manifest = read(&dir.join("Cargo.toml"))?;
        problems.extend(lints::problem(&member.name, &manifest));
        problems.extend(deps::problems(&member.name, &manifest));
        copies::check(&sources, &member.dir, &mut problems);
        unused::items(&sources, &member.dir, &manifest, &words, &mut problems);
        unused::dependencies(
            &sources,
            &member.name,
            &member.dir,
            &manifest,
            &mut problems,
        );
        lints::check_clippy_file(root, &member.dir, &mut problems)?;
        file_length::check(root, &dir, &mut problems)?;
        test_layout::check(&member.dir, &dir.join("tests"), &mut problems)?;
        manifests.push((member.name.clone(), manifest));
    }
    problems.extend(deps::test_features(&manifests));
    complexity::check(&sources, &mut problems)?;
    adr::check(root, &mut problems)?;
    parts::check(root, members, &mut problems)?;
    permissions::check(root, &sources, &mut problems)?;
    let all = fs::read_to_string(root.join("plugins/fallow/orewyn.toml"))?;
    ticks::check(&sources, &all, &mut problems);
    let dirs: Vec<&str> = members.iter().map(|m| m.dir.as_str()).collect();
    speed::check(root, &dirs, &mut problems)?;
    if !problems.is_empty() {
        bail!(
            "the coding standards are broken (docs/design/coding-standards.md):\n  {}",
            problems.join("\n  ")
        );
    }
    Ok(())
}

/// Reads and parses one manifest.
fn read(path: &Path) -> Result<Table> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))
}
