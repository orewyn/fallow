# ADR-0001. Checks run in git hooks and `cargo xtask`

Status: accepted, changed by [ADR-0015](ADR-0015-github-actions-check-pull-requests.md): GitHub Actions runs the same commands for each pull request

## Context

Every change must pass the same checks, without anyone remembering to run them. Running every check for every change is slow.

## Decision

- `cargo xtask check` is the one definition of the checks. There is no separate CI configuration.
- The pre-commit hook runs `cargo xtask check --changed --fast`, which covers only what differs from `origin/main`.
- `cargo xtask check --changed` picks tests by changed file, not by crate and dependents: a source file's own unit tests and doc tests, a test file's module, the modules that use a test helper. A manifest, a lock file, a document or an unknown path selects none.
- The full check refuses to run unless `OREWYN_FULL_CHECK` is set, which only the thread that watches main does.
- A `PreToolUse` hook (`.claude/test-guard.sh`) refuses `cargo test` and `cargo nextest run` that name no test or take the whole workspace.
- No hook and no merge runs tests; they run on main after the merge. A long hook lets main move on and stops pull requests from landing.
- One thread runs the full check on the latest main. While it fails, an issue labelled `main-broken` pauses `cargo xtask merge`, apart from the fix.
- Pull requests are squash merged.
- The lints live in `[workspace.lints]`; every crate inherits them.

## Consequences

Checks run the same way on every machine. Code with failing tests can reach main; the full check on main finds it, also when a change breaks a test of another file. Cloud threads of a project run no hook of `.claude/settings.json`; there the default command and `OREWYN_FULL_CHECK` hold the rule.
