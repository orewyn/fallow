//! What a change can break, for `cargo xtask check --changed`: the crates to
//! lint and the tests of the changed files. The rules only look at paths and
//! file text, so the same change always gives the same selection. A path no rule
//! knows lints every crate and selects no test.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use anyhow::{Result, ensure};

use super::narrow::{self, Checkout, Tests};
use crate::workspace::Member;

/// Paths that no build or test reads.
const STATIC_ONLY: [&str; 6] = [
    ".claude/",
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
    /// The tests of the changed files; `None` is every test.
    pub(super) tests: Option<Tests>,
}

impl<'a> Selection<'a> {
    /// Everything: `cargo xtask check` without `--changed`.
    pub(super) fn full(members: &'a [Member]) -> Self {
        Self {
            lint: members.iter().collect(),
            tests: None,
        }
    }

    pub(super) fn tests_anything(&self) -> bool {
        self.tests.as_ref() != Some(&Tests::default())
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
    let tests = narrow::select(&changed, members, &Checkout(root));
    let names: Vec<&str> = lint.iter().map(|m| m.name.as_str()).collect();
    eprintln!(
        "check: {} changed files; lint {names:?}; {} test filters",
        changed.len(),
        tests.filters.len()
    );
    Ok(Selection {
        lint,
        tests: Some(tests),
    })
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
    let mut reached = BTreeSet::new();
    for path in changed {
        if let Some(owner) = members.iter().find(|m| path.starts_with(&m.dir)) {
            reached.insert(owner.name.as_str());
        } else if !is_static(path) {
            return members.iter().collect();
        }
    }
    loop {
        let more: Vec<&str> = members
            .iter()
            .filter(|m| !reached.contains(m.name.as_str()))
            .filter(|m| m.deps.iter().any(|d| reached.contains(d.as_str())))
            .map(|m| m.name.as_str())
            .collect();
        if more.is_empty() {
            break;
        }
        reached.extend(more);
    }
    members
        .iter()
        .filter(|m| reached.contains(m.name.as_str()))
        .collect()
}

fn is_static(path: &str) -> bool {
    let top_level_document =
        !path.contains('/') && Path::new(path).extension().is_some_and(|e| e == "md");
    top_level_document || STATIC_ONLY.iter().any(|prefix| path.starts_with(prefix))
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
