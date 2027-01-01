//! Developer tasks. Run with `cargo xtask <task>`.
#![allow(clippy::print_stderr, reason = "a command line tool talks to its user")]

mod bench_world_gen;
mod check;
mod client_check;
mod commit_msg;
mod hooks;
mod merge;
mod record;
mod sdk;
mod standards;
mod workspace;

use std::path::{Path, PathBuf};

use anyhow::{Result, bail};

const USAGE: &str = "usage: cargo xtask <task>

tasks:
  check [--changed] [--fast | --tests]
                        --changed: lint what differs from origin/main and run the tests that the
                        change can break; --fast: no tests; --tests: only the
                        tests. Without --changed it is the full check, which
                        needs OREWYN_FULL_CHECK=1 (the thread that watches main). Installs the git hooks
  shards [--changed] --out <folder>
                        build the tests once and split them into shards, for CI
  test-times <run id>   record how long the tests took in a run on GitHub, to
                        balance the shards
  client-check --accept-eula [--settle SECONDS] [step...]
                        the real client visits the three dimensions of fallow:world-gen and
                        keeps a screenshot of each step (docs/guides/client-check.md)
  manifest              write plugins/fallow/orewyn.toml from the manifests of the parts
  permissions           write docs/reference/permissions.md from the commands and manifests
  merge <number>        squash merge a pull request once its checks pass, unless main
                        is failing
  main <status | red <reason> | green>
                        say whether main passes the full check; red pauses merges
  bench-world-gen [--server fallow,vanilla,paper,pumpkin] [--parity] [--accept-eula] [--seeds N]
                  [--first-seed N] [--size CHUNKS] [--orewyn DIR] [--generator ID]
                  [--generation-threads N] [--java-workers N]
                        pregenerate an overworld for each seed on each server and report
                        speed, CPU time and memory; --parity compares the worlds
                        (docs/guides/benchmarks.md)
  record <part> --accept-eula
                        play the cases in plugins/<part>/tests/vanilla/cases in the vanilla
                        server and write its recordings (Java 25 or newer; $JAVA picks it)
  commit-msg <file>     check a commit message (the commit-msg hook)
  install-hooks         use the git hooks in .githooks/ (cargo xtask check does this too)";

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (task, rest) = args
        .split_first()
        .map_or(("", &[][..]), |(t, r)| (t.as_str(), r));
    match task {
        "check" => check::run(rest),
        "shards" => check::shards::run(rest),
        "test-times" => check::shards::times::record(rest),
        "client-check" => client_check::run(rest),
        "manifest" => standards::write_manifest(&workspace_root()),
        "permissions" => standards::write_permissions(&workspace_root()),
        "merge" => merge::run(rest),
        "bench-world-gen" => bench_world_gen::run(rest),
        "main" => merge::main_state(rest),
        "record" => record::run(rest),
        "commit-msg" => commit_msg::run(rest),
        "install-hooks" => hooks::install(),
        _ => bail!("unknown task {task:?}\n\n{USAGE}"),
    }
}

/// The workspace root, one level above this crate's manifest.
fn workspace_root() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest.parent().unwrap_or(manifest).to_path_buf()
}
