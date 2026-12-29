//! Merging pull requests, and the pause while main is failing.
//!
//! A pull request whose required checks passed is squash merged. Another one gets
//! auto-merge, and GitHub merges it once they do.
//!
//! An open issue with the label [`BROKEN`] means the full check fails on main.
//! `cargo xtask merge` refuses then, except for a pull request labelled
//! [`FIX`]. The thread that watches main opens and closes the issue.

use std::process::Command;
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};

mod adr;

/// The label of the issue that says main is failing.
const BROKEN: &str = "main-broken";
/// The label of a pull request that repairs main.
const FIX: &str = "fixes-main";
/// What GitHub says about merging the pull request, and the commit it says it of.
const STATE: &str = r#"[.mergeable_state // "unknown", .head.sha] | @tsv"#;

/// `cargo xtask merge <number>`: squash merge, or auto-merge while the checks
/// have not passed, unless merges are paused.
pub(crate) fn run(args: &[String]) -> Result<()> {
    let number: u64 = args
        .first()
        .context("usage: cargo xtask merge <pull request number>")?
        .parse()
        .context("the pull request number is not a number")?;
    let broken = open_issues()?;
    let labels = format!("repos/{{owner}}/{{repo}}/issues/{number}");
    let labels = gh(&[&labels, "--jq", ".labels[].name"])?;
    ensure!(
        allowed(&broken, &labels),
        "merges are paused: main is failing (issue {}). Wait for the fix; the pull request \
         that fixes main takes the label {FIX:?}",
        broken.trim()
    );
    let added = adr::added(number)?;
    adr::free_numbers(&added, "main")?;
    let path = format!("repos/{{owner}}/{{repo}}/pulls/{number}");
    let (state, head) = state(&path)?;
    if !passed(&state) {
        auto_merge(number, &path)?;
        eprintln!("pull request {number} merges when its checks pass");
        return Ok(());
    }
    let merge = format!("{path}/merge");
    let squash = "merge_method=squash";
    // Only the commit that the state was said of, never a later push.
    let sha = format!("sha={head}");
    let merged = gh(&[
        "-X", "PUT", &merge, "-f", squash, "-f", &sha, "--jq", ".sha",
    ])?;
    eprintln!("merged pull request {number}");
    // Two merges at once both pass the first check. The later commit holds both records.
    adr::free_numbers(&added, merged.trim()).context(
        "the pull request is merged, but another merge took its ADR number at the same time: \
         rename its record to a free number in a new pull request",
    )?;
    Ok(())
}

/// The merge state of the pull request at `path` and its head commit. GitHub
/// works the state out only once it is asked, and says "unknown" until then.
#[allow(
    clippy::disallowed_methods,
    reason = "GitHub answers in its own time, and only asking again tells"
)]
fn state(path: &str) -> Result<(String, String)> {
    let mut answer = gh(&[path, "--jq", STATE])?;
    for _ in 0..10 {
        if !answer.starts_with("unknown\t") {
            break;
        }
        thread::sleep(Duration::from_secs(1));
        answer = gh(&[path, "--jq", STATE])?;
    }
    let (state, head) = answer
        .trim_end()
        .split_once('\t')
        .context("GitHub gave no merge state")?;
    Ok((state.to_owned(), head.to_owned()))
}

/// Whether the required checks passed. A merge is asked for only then: GitHub
/// lets someone who may bypass the ruleset merge without them.
fn passed(state: &str) -> bool {
    matches!(state, "clean" | "unstable" | "has_hooks")
}

/// `gh pr merge` needs GraphQL, which the proxy of a Claude Code cloud session
/// refuses. That proxy has a path of its own for it.
fn auto_merge(number: u64, path: &str) -> Result<()> {
    let porcelain = Command::new("gh")
        .args(["pr", "merge", &number.to_string(), "--auto", "--squash"])
        .status()
        .context("running gh")?;
    if porcelain.success() {
        return Ok(());
    }
    let proxy = format!("{path}/ccr/auto_merge");
    gh(&["-X", "PUT", &proxy, "-f", "merge_method=squash"]).context("auto-merge is not on")?;
    Ok(())
}

/// `cargo xtask main <status | red <reason> | green>`.
pub(crate) fn main_state(args: &[String]) -> Result<()> {
    let broken = open_issues()?;
    let numbers: Vec<&str> = broken.split_whitespace().collect();
    match args.first().map(String::as_str) {
        Some("status") if numbers.is_empty() => eprintln!("main is green"),
        Some("status") => eprintln!("main is failing: issue {}", broken.trim()),
        Some("red") if numbers.is_empty() => pause(&args.get(1..).unwrap_or_default().join(" "))?,
        Some("red") => eprintln!("merges are paused already: issue {}", broken.trim()),
        Some("green") => {
            for number in numbers {
                let path = format!("repos/{{owner}}/{{repo}}/issues/{number}");
                gh(&["-X", "PATCH", &path, "-f", "state=closed"])?;
            }
            eprintln!("merges are open");
        }
        _ => bail!("usage: cargo xtask main <status | red <reason> | green>"),
    }
    Ok(())
}

/// Opens the issue that pauses merges.
fn pause(reason: &str) -> Result<()> {
    ensure!(!reason.is_empty(), "say what fails: main red <reason>");
    gh(&[
        "repos/{owner}/{repo}/issues",
        "-f",
        "title=main is failing: merges are paused",
        "-f",
        &format!("body={reason}"),
        "-f",
        &format!("labels[]={BROKEN}"),
    ])?;
    eprintln!("merges are paused");
    Ok(())
}

/// The numbers of the open issues that pause merges, one for each line.
fn open_issues() -> Result<String> {
    let path = format!("repos/{{owner}}/{{repo}}/issues?state=open&labels={BROKEN}");
    gh(&[&path, "--jq", ".[].number"])
}

fn allowed(broken: &str, labels: &str) -> bool {
    broken.trim().is_empty() || labels.lines().any(|l| l == FIX)
}

fn gh(args: &[&str]) -> Result<String> {
    let output = Command::new("gh")
        .arg("api")
        .args(args)
        .output()
        .context("running gh")?;
    ensure!(
        output.status.success(),
        "gh api failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_green_main_takes_every_merge() {
        assert!(allowed("\n", ""));
    }

    #[test]
    fn only_passed_checks_lead_to_a_merge() {
        assert!(passed("clean"));
        assert!(passed("unstable"));
        for state in ["blocked", "behind", "dirty", "draft", "unknown"] {
            assert!(!passed(state), "{state}");
        }
    }

    #[test]
    fn a_failing_main_takes_only_the_fix() {
        assert!(!allowed("12\n", "docs\n"));
        assert!(allowed("12\n", "docs\nfixes-main\n"));
    }
}
