# ADR-0559. Pull requests merge without a queue and main runs every test

## Context

The merge queue ran the checks again for each pull request before it merged. The repository merges without it, which replaces what ADR-0041 ends.

## Decision

- The ruleset of main requires `Result` on the pull request, with no merge queue, and does not require the branch to be up to date.
- A pull request runs Lint and the tests of what it can break.
- Every test runs on main: after each push of code, once a night and by hand.
- `cargo xtask merge` merges a pull request whose checks passed, and else turns on auto-merge.

## Consequences

- A test that a pull request did not run, or two pull requests that pass alone and fail together, can break main. The run on main shows it after the merge, and a fix follows.
- A pull request can merge on checks that ran against an older main.
