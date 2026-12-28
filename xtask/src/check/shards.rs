//! `cargo xtask shards`: the tests of a change, built once and split over
//! runners. It writes into a folder the built tests of each package and one list
//! of tests for each runner, for the jobs of the merge queue and of the nightly
//! run (`.github/scripts/run-shard.sh`,
//! docs/adr/ADR-0044-the-queue-runs-every-test-in-shards.md).

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::affected::{self, Selection};
use super::{hooks, suite};
use crate::{workspace, workspace_root};
use package::Package;

mod orewyn_build;
mod package;
mod plan;
pub(crate) mod times;

const USAGE: &str = "usage: cargo xtask shards [--changed] --out <folder>";

/// `cargo xtask shards [--changed] --out <folder>`: writes `matrix`, the numbers
/// of the shards as JSON, and for each a file with its tests. A few quick tests
/// run here instead, and the matrix is empty.
pub(crate) fn run(args: &[String]) -> Result<()> {
    let root = workspace_root();
    let out = out_folder(args).context(USAGE)?;
    fs::create_dir_all(&out)?;
    let members = workspace::members(&root)?;
    let scope = if args.iter().any(|a| a == "--changed") {
        affected::since_main(&root, &members)?
    } else {
        Selection::full(&members)
    };
    hooks::ensure_installed()?;
    let count = if scope.tests.is_empty() {
        0
    } else {
        suite::tools_installed(&root)?;
        let packages = package::build(&root, &members, &scope.tests)?;
        doc_tests(&root, &packages)?;
        split(&root, &packages, &out)?
    };
    let numbers: Vec<usize> = (1..=count).collect();
    fs::write(out.join("matrix"), serde_json::to_string(&numbers)?)?;
    Ok(())
}

fn out_folder(args: &[String]) -> Option<PathBuf> {
    let at = args.iter().position(|a| a == "--out")?;
    args.get(at + 1).map(PathBuf::from)
}

/// Plans the shards and writes them, or runs the tests if they are quick. Says
/// how many shards there are.
fn split(root: &Path, packages: &[Package], out: &Path) -> Result<usize> {
    let times = times::Times::read(root)?;
    let mut tests = Vec::new();
    for package in packages {
        tests.extend(package.tests(root, &times)?);
    }
    let shards = plan::shards(tests);
    if shards.is_empty() {
        for package in packages {
            package.run(root)?;
        }
        return Ok(0);
    }
    for (number, shard) in (1..).zip(&shards) {
        eprintln!("shard {number}: {}", plan::describe(shard));
        fs::write(out.join(format!("shard-{number}")), plan::lines(shard))?;
    }
    for package in packages {
        if shards.iter().flatten().any(|t| t.package == package.name) {
            package.archive(root, out)?;
        }
    }
    Ok(shards.len())
}

/// The doc tests, which nextest does not run.
fn doc_tests(root: &Path, packages: &[Package]) -> Result<()> {
    for package in packages.iter().filter(|p| !p.doc_tests.is_empty()) {
        let mut args = vec!["test", "--doc"];
        args.extend(package.doc_tests.iter().flat_map(|p| ["-p", p.as_str()]));
        args.extend(package.features());
        package.cargo_env(root, "doc tests", &args)?;
    }
    Ok(())
}
