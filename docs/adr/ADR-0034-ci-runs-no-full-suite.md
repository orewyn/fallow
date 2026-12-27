# ADR-0034. CI runs the suites of the changed crates and no full suite

## Context

The account has 20 runners and often uses all of them. The full suite ran after each merge and each pull request. Each plugin and crate already has a test suite of its own.

## Decision

GitHub Actions runs no full suite, on pull requests or on main. A pull request runs the whole test suite of each crate and plugin that it changed, and of no other. This changes [ADR-0020](ADR-0020-only-the-tests-of-the-change-block-a-merge.md).

## Consequences

- A run uses two runners at a time instead of four.
- A change can break a test of a crate or plugin that depends on it, and no job shows it until a later change runs that test.
