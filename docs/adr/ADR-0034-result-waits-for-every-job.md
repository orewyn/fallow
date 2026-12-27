# ADR-0034. Result waits for every job of a pull request

## Context

A required check must report on every pull request, and a job that was skipped must not block it. With only the lints and the tests of the change in that check, a pull request could merge although another job failed.

## Decision

`Result` needs every job of the check that runs for a pull request. It passes when `Gate` passed and each other job passed or was skipped, and fails when one failed or was cancelled. The ruleset of main requires `Result` and no other check. Lint fails when a job is missing from `Result`. This changes [ADR-0020](ADR-0020-only-the-tests-of-the-change-block-a-merge.md) and [ADR-0033](ADR-0033-a-merge-waits-for-the-result-check.md).

## Consequences

- A merge waits for the full suite.
- While a job fails on main, only a pull request that repairs it, or one on which that job is skipped, can merge.
