# Coding standards

This file says how the Rust is written and which check enforces each rule. [principles.md](principles.md) holds the design principles. A rule without a check is marked **review**: a reviewer or an agent applies it by hand until a check exists.

The order of preference for a new rule is: the type system, a lint, a `cargo xtask check` step, a test, and only then prose.

## Where the rules are enforced

| Guardrail | Where | What it holds |
|---|---|---|
| Lints | `[workspace.lints]` in the root `Cargo.toml`, `clippy.toml` | The rules below marked **lint** |
| Lint inheritance | `cargo xtask check`, step "coding standards" | Every member has `[lints] workspace = true`; a crate's own `clippy.toml` repeats the root file |
| Dependencies | the same step | A dependency is stated in `[workspace.dependencies]`, and every crate takes it from there |
| Sizes | the same step, clippy | 250 lines per hand-written file, 80 lines per function |
| Complexity | the same step | A complexity of 20 per hand-written function ([Simplicity](#simplicity)) |
| Copies | the same step | No block of 12 or more equal lines of code in two places of a crate ([Simplicity](#simplicity)) |
| Unused code | the same step | No `pub` item and no dependency that nothing names ([Simplicity](#simplicity)) |
| Parts | the same step | Every part has its package in `plugins/` and its tables in the package `fallow`; a package of several plugins names each in `orewyn::export!`, and each requests the permissions of all of them; a crate in `crates/` has two or more plugins that use it and depends on none; no part depends on a part its "Needs" does not list, and nothing on a product other than Orewyn ([ADR-0012](../adr/ADR-0012-one-package-for-each-part.md)) |
| One feature set | the same step | A crate that takes `orewyn-sdk` with `test` asks, in `[dev-dependencies]`, for every feature that any member asks of it ([ADR-0684](../adr/ADR-0684-every-test-build-asks-for-one-feature-set-of-the-sdk.md)) |
| Test layout | the same step | A crate's integration tests are one binary, `tests/it/`, and every file in it is compiled |
| Speed of the build | the same step | The release profile has `opt-level = 3` for every package, the plugins are compiled with `simd128` ([ADR-0029](../adr/ADR-0029-the-plugins-are-compiled-with-simd.md)), and every README builds packages with `--release` |
| Sleeping ticks | the same step | The tick of a plugin sleeps while nobody is online (`when = "players-online"` on `orewyn:instance/tick`), and `#[orewyn::start]` starts no timer of one tick. A `// every tick:` comment above the line states why one does not |
| ADR numbers | the same step, `cargo xtask merge` | An ADR is named `ADR-NNNN-title.md`; a new one takes the next free number; no two share a number. The merge compares the numbers with main before it and again on the commit that it made; when two merges at once took one number, the record merged later is renamed to the next free number |
| Speed and outcome | the tests in `plugins/fallow-world-gen/src/provider/tests/budget.rs` | Generated chunks keep their fingerprint; work grows linearly, nothing is made twice, and allocations stay within budgets that only go down |
| Commit messages | the `commit-msg` hook | Conventional commits; a `fix:` changes a test |
| Hooks | `.githooks/`, installed by any `cargo xtask check` | The fast checks of what changed before each commit, and no tests |
| Test scope | `cargo xtask check`, `.claude/test-guard.sh` | A thread runs only the tests it wrote; `--changed` runs only the suites of the changed crates and plugins; the full check runs only when `OREWYN_FULL_CHECK` is set by the thread that watches main |
| Workflows | `gh actions-lock --verify`, `zizmor` and `actionlint`, in the job `Lint` of [GitHub Actions](../guides/github-actions.md) | Locked actions, read-only tokens, no untrusted text in a script |
| Merges | `cargo xtask merge` | Squash merge, and none while the full check fails on main but for its fix. The ruleset of main refuses it until the `Result` check passed ([ADR-0033](../adr/ADR-0033-a-merge-waits-for-the-result-check.md)) |

## Lint exceptions

- **lint**: every `#[allow]` or `#[expect]` has `reason = "..."`.
- **review**: allow the narrowest item, never a whole crate. Prefer `#[expect]`, so the attribute fails when the lint no longer fires.

## Types and API

- **lint**: no unsafe code; every public item has a doc comment.
- **review**: newtypes for IDs and units, enums instead of booleans and strings.
- **review**: `#[non_exhaustive]` on public enums that can grow; `#[must_use]` on results and builders.
- **review**: accept the most general borrowed type (`&str`, `&[T]`, `impl AsRef<Path>`), return owned types.
- **lint**: no `as` cast that can lose data or does nothing.

## Simplicity

- **`cargo xtask check`**: a function has a complexity of at most 20. Each `if`, `else`, `match`, loop and run of `&&` or `||` costs one, and an `if`, a `match` or a loop costs one more for each level it is nested in. A flat `match` costs one, however many arms it has. Return early, or move the nested part into a function with a name that says what it does; do not split a function into parts that only make sense together.
- A function that has to score more says so on the line above it: `// complexity: 24, <reason>`. The number is its score, so it can only go down.
- **`cargo xtask check`**: code is written once. Twelve or more equal lines in two places of a crate move to a function that both call. Tests may repeat their setup. A copy that has to stay says why on the line above it: `// copy: <reason>`.
- **`cargo xtask check`**: nothing stands in the code that nothing uses. The compiler warns of unused private items; the check finds a `pub` item whose name stands nowhere else, and a dependency that the crate never names. Remove it: git keeps it. A library with users in other repositories has `public-api = true` in `[package.metadata.standards]`, and `unnamed-dependencies` in the same table gives the reason for a dependency that no code names.
- **lint**: no line that stands in both branches, no pattern where a comparison does, no function that only maps an `Option` its caller could map, and no bound stated twice.
- **review**: the simplest design that meets the need: no option, trait, layer or parameter for a use that does not exist yet.

## Errors and panics

- **lint**: no `unwrap`, `expect`, `panic`, `todo` or `unreachable` outside tests.
- **review**: an error says what failed and with which input. Never drop an error silently.
- **review**: index and slice only where the bound was just checked; otherwise use `get`.

## Memory and efficiency

- **lint**: clone a shared pointer as `Arc::clone(&x)`; no needless copy, collection or large move; no unbounded channel.
- **lint**: no work or allocation for a value that may not be used, and no array, cast or copy of a struct made only to be taken apart again.
- **review**: every collection that lives longer than one request has a stated bound. Every length from outside is checked against a limit before memory is reserved for it.
- **review**: measure before optimising, and keep the measurement as a benchmark.

- **lint**: entities go into a chunk's saved data in one write, never one `Chunk::add_entity` at a time.
- **test**: a writer of structure blocks walks only the part of a box that is in the chunk, and what reaches a chunk is found once.
- **test**: generation stays within its budget of allocations for each chunk, and a fix of a slowdown adds a check of the behaviour that caused it, by counting, never by timing.

## Concurrency and async

- **lint**: no lock held across an `.await` or a whole `match`; an atomic instead of a mutex around a flag or a counter.
- **review**: no blocking call in async code; every network wait has a timeout; tasks are safe to cancel at every `.await`.

## Determinism

- **lint**: `BTreeMap` and `BTreeSet`, not `HashMap` and `HashSet`, so every run has the same order.
- **lint**: no `ctx.operator_level`: a plugin declares a named permission and asks `ctx.has_permission`, so that a permission plugin decides (`clippy.toml`).
- **review**: no clock or unseeded randomness in a result that must repeat.

## Output

- **lint**: a library logs with `tracing` and never prints. Command-line tools print, with a reasoned `allow`; tests may print (`clippy.toml`).

## Tests

- A behaviour change has an integration test that asserts what a user observes. A `fix:` commit changes a test.
- **review**: a test checks behaviour, not a constant or a copy of the implementation.
- **review**: never skip, ignore or weaken a test to make a check pass. A flaky test is fixed.
