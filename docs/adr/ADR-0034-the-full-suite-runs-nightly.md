# ADR-0034. A change runs its own suites, and the full suite runs nightly

## Context

The account has 20 runners and often uses all of them. The full suite ran after each merge and each pull request. Each plugin and crate already has a test suite of its own.

## Decision

GitHub Actions runs the full suite, on one runner, once a night on main, and when someone starts the workflow by hand. No pull request or merge runs it. A pull request runs the whole test suite of each crate and plugin that it changed, and of no other. This changes [ADR-0020](ADR-0020-only-the-tests-of-the-change-block-a-merge.md). A job that has nothing new to check does not run: a merge of documents that no test reads builds nothing on main. The nightly run restores no build, and main keeps a build only from a job that passed.

## Consequences

- A pull request or merge uses two runners at a time instead of four.
- A change that breaks a test of a crate or plugin that depends on it shows in the next nightly run, not in its pull request.
