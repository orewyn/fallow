//! What a change can break, for `cargo xtask check --changed` and
//! `cargo xtask shards`: the crates to lint, and the tests to run
//! (`impact.rs`). The rules only read the change and the code, so the same
//! change always gives the same selection.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use anyhow::{Result, ensure};

use super::impact::{self, Tested};
use crate::workspace::Member;

/// Paths that no build or test reads.
const STATIC_ONLY: [&str; 7] = [
    ".claude/",
    ".github/ISSUE_TEMPLATE/",
    ".githooks/",
    "docs/",
    ".gitignore",
    ".copier-answers.yml",
    "LICENSE",
];

/// What one check run covers.
pub(super) struct Selection<'a> {
    /// The crates to lint.
    pub(super) lint: Vec<&'a Member>,
    /// The tests to run.
    pub(super) tests: Vec<Tested<'a>>,
}

impl<'a> Selection<'a> {
    /// Everything: `cargo xtask check` without `--changed`.
    pub(super) fn full(members: &'a [Member]) -> Self {
        Self {
            lint: members.iter().collect(),
            tests: members.iter().map(Tested::whole).collect(),
        }
    }
}

/// The selection for everything that differs from where the branch left
/// `origin/main`, uncommitted and new files included.
pub(super) fn since_main<'a>(root: &Path, members: &'a [Member]) -> Result<Selection<'a>> {
    let base = base(root)?;
    let mut changed = git(root, &["diff", "--name-only", "--no-renames", &base])?;
    changed.push_str(&git(root, &["ls-files", "--others", "--exclude-standard"])?);
    let changed: Vec<&str> = changed.lines().collect();
    let lint = select(&changed, members);
    let tests = impact::tested(&changed, members, &impact::test_files(root, members)?);
    eprintln!(
        "check: {} changed files; lint {:?}; test {:?}",
        changed.len(),
        names_of(&lint),
        tests.iter().map(|t| &t.member.name).collect::<Vec<_>>()
    );
    Ok(Selection { lint, tests })
}

fn names_of<'a>(members: &[&'a Member]) -> Vec<&'a str> {
    members.iter().map(|m| m.name.as_str()).collect()
}

/// Where to compare from. Without `origin/main` only what is not committed
/// counts, and before the first commit every file does: a missing base never
/// widens the run to the whole repository's history.
fn base(root: &Path) -> Result<String> {
    let found = git(root, &["merge-base", "origin/main", "HEAD"])
        .or_else(|_| git(root, &["rev-parse", "--verify", "HEAD"]))
        .or_else(|_| git(root, &["hash-object", "-t", "tree", "/dev/null"]))?;
    Ok(found.trim().to_owned())
}

fn git(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git").current_dir(root).args(args).output()?;
    ensure!(output.status.success(), "git {} failed", args.join(" "));
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The members to lint: the ones that hold a changed path and every member that
/// depends on one of those.
fn select<'a>(changed: &[&str], members: &'a [Member]) -> Vec<&'a Member> {
    let mut owners = BTreeSet::new();
    for path in changed {
        if let Some(owner) = members.iter().find(|m| path.starts_with(&m.dir)) {
            owners.insert(owner.name.as_str());
        } else if !is_static(path) {
            return members.iter().collect();
        }
    }
    let reached = dependents(owners, members);
    members
        .iter()
        .filter(|m| reached.contains(m.name.as_str()))
        .collect()
}

/// `reached` and every member that depends on one of them, directly or not.
pub(super) fn dependents<'a>(
    mut reached: BTreeSet<&'a str>,
    members: &'a [Member],
) -> BTreeSet<&'a str> {
    loop {
        let more: Vec<&str> = members
            .iter()
            .filter(|m| !reached.contains(m.name.as_str()))
            .filter(|m| m.deps.iter().any(|d| reached.contains(d.as_str())))
            .map(|m| m.name.as_str())
            .collect();
        if more.is_empty() {
            return reached;
        }
        reached.extend(more);
    }
}

pub(super) fn is_static(path: &str) -> bool {
    let top_level_document = !path.contains('/') && is_markdown(path);
    top_level_document || STATIC_ONLY.iter().any(|prefix| path.starts_with(prefix))
}

pub(super) fn is_markdown(path: &str) -> bool {
    Path::new(path).extension().is_some_and(|e| e == "md")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `core` ← `server`; `tool` stands alone.
    fn members() -> Vec<Member> {
        [("core", ""), ("server", "core"), ("tool", "")]
            .map(|(name, dep)| Member {
                name: name.to_owned(),
                dir: format!("crates/{name}/"),
                deps: [dep.to_owned()].into(),
                lib: true,
            })
            .into()
    }

    fn names(changed: &[&str]) -> Vec<String> {
        let members = members();
        let selected = select(changed, &members);
        selected.iter().map(|m| m.name.clone()).collect()
    }

    #[test]
    fn documents_select_no_crate() {
        assert!(names(&["README.md", "docs/adr/ADR-0001-a.md"]).is_empty());
    }

    #[test]
    fn a_crate_selects_its_dependents() {
        assert_eq!(names(&["crates/core/src/lib.rs"]), ["core", "server"]);
        assert_eq!(names(&["crates/server/src/lib.rs"]), ["server"]);
    }

    #[test]
    fn an_unknown_path_lints_every_crate() {
        assert_eq!(names(&["Cargo.lock"]).len(), 3);
    }
}
