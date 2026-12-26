# i0135. GitHub Actions checks pull requests

Status: accepted (changes [ADR i0001](i0001-checks-in-git-hooks.md); how actions are pinned is changed by [ADR i0147](i0147-actions-are-locked-in-a-lockfile.md))

## Context

The checks ran in git hooks and in one thread because the minutes of a private repository are paid. Standard runners are free for a public repository, which this one will be. Anyone can open a pull request against a public repository, and only contributors may start a run. [orewyn decided the same](https://github.com/orewyn/orewyn/blob/main/docs/adr/i1765-github-actions-check-pull-requests.md), and its reasons hold here.

## Decision

- `.github/workflows/check.yml` runs for each pull request and each new main: the static checks (`cargo xtask check --fast`), the tests of the changed files (`--changed --tests`) and the full suite in shards (`--tests --shard`). The job `Result` sums them up and is the only one that a ruleset requires.
- A shard takes whole plugins, because `cargo orewyn test` runs all tests of one plugin.
- The settings of the repository decide who starts a run ([guide](../guides/github-actions.md#before-the-repository-is-public)). The job `Gate` also refuses a pull request from a fork, and `Result` then fails.
- No workflow uses `pull_request_target`, `workflow_run` or a comment as its trigger, none reads a secret, and each token only reads the code. Actions are pinned to commits and tools to checksums.
- The caches that other branches read are written by main only. They hold Minecraft's data; an artifact, which anyone can download, never does.
- Nothing runs while the repository is private. Until the owner says that a pull request waits for `Result`, merges go on as before.

## Consequences

- A pull request shows what it breaks before the merge.
- A contribution from a fork is checked only after a contributor has read it and pushed it to a branch here.
- The first run after a new SDK commit builds `cargo orewyn` and extracts the data again.
