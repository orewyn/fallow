//! How `check.yml` gives its shards the SDK that the build of the run kept.

/// The text of the job that runs one shard.
fn shard_job() -> &'static str {
    let workflow = include_str!("../../../.github/workflows/check.yml");
    let from = workflow
        .split_once("\n  test:\n")
        .map_or("", |(_, job)| job);
    from.split_once("\n  prune:\n").map_or("", |(job, _)| job)
}

/// GitHub deletes caches when a repository holds too many, also between the
/// build of a run and its shards.
#[test]
fn a_shard_makes_the_sdk_when_its_cache_is_gone() {
    let job = shard_job();
    assert!(!job.contains("fail-on-cache-miss"), "{job}");
    assert!(
        job.contains("if: steps.sdk.outputs.cache-hit != 'true'\n        run: .github/sdk.sh\n"),
        "{job}"
    );
}
