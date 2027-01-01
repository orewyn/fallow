//! `cargo xtask check`: every check of the repository, run on the latest main
//! by one thread. With `--changed` it lints what differs from main and runs
//! the test suites of the crates and plugins that the change can break. `--fast` leaves the tests
//! out and `--tests` the static checks, so that the jobs of a pull request each
//! run one half.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, ensure};

use crate::workspace::{self, Member};
use crate::{hooks, standards, workspace_root};
use affected::Selection;

mod affected;
mod impact;
#[cfg(test)]
mod keep_built_tests;
mod lint;
pub(crate) mod shards;
mod suite;

/// Set by the thread that watches main, the only one to run every test.
const FULL: &str = "OREWYN_FULL_CHECK";

pub(crate) fn run(args: &[String]) -> Result<()> {
    let root = workspace_root();
    let fast = args.iter().any(|a| a == "--fast");
    let changed = args.iter().any(|a| a == "--changed");
    let only_tests = args.iter().any(|a| a == "--tests");
    ensure!(
        !(fast && only_tests),
        "--fast leaves the tests out and --tests runs nothing else: use one of them"
    );
    ensure!(
        changed || fast || std::env::var_os(FULL).is_some(),
        "the full check is for the thread that watches main. Check your own change with \
         `cargo xtask check --changed`, which tests only what your change can break. \
         Watching main: {FULL}=1 cargo xtask check"
    );
    let members = workspace::members(&root)?;
    let scope = if changed {
        affected::since_main(&root, &members)?
    } else {
        Selection::full(&members)
    };
    hooks::ensure_installed()?;
    if !fast && !scope.tests.is_empty() {
        suite::tools_installed(&root)?;
    }
    if !only_tests {
        static_checks(&root, &members, &scope.lint)?;
    }
    if !fast {
        suite::run(&root, &scope)?;
    }
    eprintln!("all checks passed");
    Ok(())
}

/// The checks that need no tests: format, standards, lints. The standards take a second,
/// so they come before the build that clippy needs.
fn static_checks(root: &Path, members: &[Member], selected: &[&Member]) -> Result<()> {
    cargo(root, "format", &["fmt", "--all", "--check"])?;
    standards::check(root, members)?;
    lint::run(root, selected)?;
    Ok(())
}

/// Every test of the `selected` crates: nextest runs every test binary at once,
/// but no doc tests, and only a library has those.
fn every_test(root: &Path, selected: &[&Member]) -> Result<()> {
    if selected.is_empty() {
        return Ok(());
    }
    let mut args = vec!["nextest", "run", "--all-features", "--no-tests=pass"];
    args.extend(packages(selected.iter().copied()));
    cargo(root, "tests", &args)?;
    let libraries: Vec<&Member> = selected.iter().copied().filter(|m| m.lib).collect();
    if libraries.is_empty() {
        return Ok(());
    }
    let mut args = vec!["test", "--all-features", "--doc"];
    args.extend(packages(libraries));
    cargo(root, "doc tests", &args)
}

fn packages<'a>(members: impl IntoIterator<Item = &'a Member>) -> Vec<&'a str> {
    members
        .into_iter()
        .flat_map(|m| ["-p", m.name.as_str()])
        .collect()
}

pub(crate) fn cargo(root: &Path, name: &str, args: &[&str]) -> Result<()> {
    eprintln!("check: {name}");
    let status = Command::new(env!("CARGO"))
        .current_dir(root)
        .args(args)
        .status()
        .with_context(|| format!("running {name}"))?;
    ensure!(
        status.success(),
        "check failed: {name} (cargo {})",
        args.join(" ")
    );
    Ok(())
}
