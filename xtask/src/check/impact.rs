//! Which tests a change can break, read from the paths and the code:
//! a changed package runs its own tests and those of every package that depends
//! on it or loads its plugin in a test, a changed test file runs its own module,
//! and a path that no rule knows runs everything
//! (docs/adr/ADR-0044-the-queue-runs-every-test-a-change-can-break.md).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::affected::{dependents, is_markdown, is_static};
use crate::workspace::Member;

/// A package whose tests run.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Tested<'a> {
    pub(super) member: &'a Member,
    /// The modules of its `tests/it` that run; `None` is every test of the package.
    pub(super) modules: Option<BTreeSet<String>>,
}

impl<'a> Tested<'a> {
    pub(super) fn whole(member: &'a Member) -> Self {
        Self {
            member,
            modules: None,
        }
    }
}

/// The Rust files under the `tests/` of each package: the path below it, and the text.
pub(super) type TestFiles = BTreeMap<String, Vec<(String, String)>>;

pub(super) fn test_files(root: &Path, members: &[Member]) -> Result<TestFiles> {
    members
        .iter()
        .map(|member| {
            let tests = root.join(&member.dir).join("tests");
            let mut files = Vec::new();
            for path in rust_files(&tests)? {
                let text = fs::read_to_string(&path)
                    .with_context(|| format!("reading {}", path.display()))?;
                let below = path.strip_prefix(&tests)?.display().to_string();
                files.push((below, text));
            }
            Ok((member.name.clone(), files))
        })
        .collect()
}

fn rust_files(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    if !folder.is_dir() {
        return Ok(files);
    }
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            files.extend(rust_files(&path)?);
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
    Ok(files)
}

/// The packages whose tests the `changed` paths can break.
pub(super) fn tested<'a>(
    changed: &[&str],
    members: &'a [Member],
    files: &TestFiles,
) -> Vec<Tested<'a>> {
    let mut code = BTreeSet::new();
    let mut whole = BTreeSet::new();
    let mut modules: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for path in changed {
        let Some(owner) = members.iter().find(|m| path.starts_with(&m.dir)) else {
            if is_static(path) {
                continue;
            }
            return members.iter().map(Tested::whole).collect();
        };
        let below = path.strip_prefix(&owner.dir).unwrap_or_default();
        if is_markdown(below) {
        } else if !below.starts_with("tests/") {
            code.insert(owner.name.as_str());
        } else if let Some(module) = own_module(below, files.get(&owner.name)) {
            modules.entry(&owner.name).or_default().insert(module);
        } else {
            whole.insert(owner.name.as_str());
        }
    }
    // Every package that is built from changed code, then whoever loads one of those.
    let built = dependents(code, members);
    let loads = members.iter().filter(|m| {
        files
            .get(&m.name)
            .is_some_and(|files| built.iter().any(|name| names(files, name)))
    });
    whole.extend(loads.map(|m| m.name.as_str()));
    whole.extend(built);
    members
        .iter()
        .filter_map(|member| {
            if whole.contains(member.name.as_str()) {
                return Some(Tested::whole(member));
            }
            let modules = modules.remove(member.name.as_str())?;
            Some(Tested {
                member,
                modules: Some(modules),
            })
        })
        .collect()
}

/// Whether a test names the package, which is how it loads its plugin.
fn names(files: &[(String, String)], package: &str) -> bool {
    let quoted = format!("\"{package}\"");
    files.iter().any(|(_, text)| text.contains(&quoted))
}

/// The module of `tests/it` that holds `below`, when no other module uses it.
fn own_module(below: &str, files: Option<&Vec<(String, String)>>) -> Option<String> {
    let inside = below.strip_prefix("tests/it/")?;
    let module = match inside.split_once('/') {
        Some((folder, _)) => folder,
        None => inside.strip_suffix(".rs")?,
    };
    let (file, folder) = (format!("it/{module}.rs"), format!("it/{module}/"));
    let used = format!("{module}::");
    let shared = files
        .into_iter()
        .flatten()
        .any(|(path, text)| *path != file && !path.starts_with(&folder) && text.contains(&used));
    (module != "main" && !shared).then(|| module.to_owned())
}

#[cfg(test)]
mod tests;
