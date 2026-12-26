# ADR-0020. Only the lints and the tests of the change block a merge

## Context

The full suite takes too long to wait for, and a pull request needs its answer within minutes. Every run compiled the workspace from nothing, and CodeQL's default setup scanned the Rust code in each pull request, which held the runners. This changes [ADR-0015](ADR-0015-github-actions-check-pull-requests.md).

## Decision

- `Result` waits for `Gate`, `Lint` and `Tests of the change` only. In a pull request, `Lint` is `cargo xtask check --changed --fast`.
- The full suite also runs in each pull request, after the fast jobs passed. It informs and blocks nothing.
- The two fast jobs start from the build of main, which main keeps in the cache with the compiler's incremental data. `keep-built.sh` gives each file that did not change the time it had at that build, so cargo compiles only what the change touches.
- `codeql.yml` scans the code of main once a day, and the default setup of CodeQL is off. Its jobs may write security findings, which is the one write permission of a workflow.

## Consequences

- A merge can break a test that the change did not touch. The full suite on main finds it.
- A security finding shows up to a day after the merge that brought it.
- A new commit of the SDK compiles nearly everything, and its pull request is slow.
