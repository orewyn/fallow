//! The merge queue of main.

use std::process::Command;
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};

use super::gh;

/// The status, the id of the request and the message of an asynchronous merge.
const ANSWER: &str = r#"[.status, .details.uuid // "", .details.message // ""] | @tsv"#;

/// Whether the rules of main require the queue. GitHub refuses to say for a
/// private repository without rulesets, which has none.
pub(super) fn required() -> bool {
    gh(&[
        "repos/{owner}/{repo}/rules/branches/main",
        "--jq",
        ".[].type",
    ])
    .is_ok_and(|rules| rules.lines().any(|rule| rule == "merge_queue"))
}

/// Adds pull request `number` to the queue, or turns on auto-merge when its
/// checks have not passed yet.
pub(super) fn add(number: u64) -> Result<()> {
    let path = format!("repos/{{owner}}/{{repo}}/pulls/{number}");
    if request(&path)? {
        eprintln!("pull request {number} is in the merge queue");
    } else {
        auto_merge(number, &path)?;
        eprintln!("pull request {number} enters the merge queue when its checks pass");
    }
    Ok(())
}

/// Asks for the pull request at `path` to be queued, and waits for the answer.
#[allow(
    clippy::disallowed_methods,
    reason = "GitHub answers in its own time, and only asking again tells"
)]
fn request(path: &str) -> Result<bool> {
    let merge = format!("{path}/merge-async");
    let action = "merge_action=merge_queue";
    let mut answer = gh(&["-X", "PUT", &merge, "-f", action, "--jq", ANSWER])?;
    for _ in 0..60 {
        let mut fields = answer.trim_end().split('\t');
        let status = fields.next().unwrap_or_default();
        let id = fields.next().unwrap_or_default();
        let message = fields.next().unwrap_or_default();
        if status != "pending" {
            return queued(status, message);
        }
        thread::sleep(Duration::from_secs(1));
        answer = gh(&[&format!("{merge}/{id}"), "--jq", ANSWER])?;
    }
    bail!("GitHub did not say within a minute whether the pull request is queued")
}

/// Whether the answer says that the pull request is queued. `false` when only
/// its checks keep it out.
fn queued(status: &str, message: &str) -> Result<bool> {
    if matches!(status, "enqueued" | "merged") {
        return Ok(true);
    }
    ensure!(
        message.contains("Required status check"),
        "GitHub did not queue the pull request: {message}"
    );
    Ok(false)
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

#[cfg(test)]
mod tests {
    use super::queued;

    #[test]
    fn only_missing_checks_lead_to_auto_merge() {
        assert!(queued("enqueued", "").unwrap());
        let missing = r#"Pull request Required status check "Result" is expected."#;
        assert!(!queued("failed", missing).unwrap());
        assert!(queued("failed", "Pull request has merge conflicts").is_err());
    }
}
