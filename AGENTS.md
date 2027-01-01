# Agent instructions for Fallow

Vanilla features that a server runs without and a survival server wants.

Design: [docs/design/](docs/design/): [the boundary with Orewyn](docs/design/boundary.md) and [the plugins and libraries](docs/design/plugins.md), whose [key rules](docs/design/plugins.md#keys) hold for every ID (`fallow:`, never `vanilla:`). Decisions: [docs/adr/](docs/adr/). Background: [docs/context/](docs/context/). Facts to look up: [docs/reference/](docs/reference/). This file is the single source of agent rules; other files link here.

## Project map

| Path | What it is |
|---|---|
| `plugins/fallow-<part>` | One package for each part of the [parts table](docs/design/plugins.md#parts): `orewyn.toml`, `src/plugin.rs` and the rules of the part |
| `crates/<name>` | Code that two or more plugins share, and nothing else |
| `plugins/fallow` | The package of every plugin: a generated manifest with every table, the `plugin.rs` of every part, and its tests |
| `examples` | Plugins of another author that link the rules of a part |
| `xtask` | Developer tasks: `check`, `merge`, the git hooks, benchmarks |
| `docs` | Design, decisions, context and reference |

## Commands

| Task | Command |
|---|---|
| Set up hooks | Nothing to do: any `cargo xtask check` installs them (`cargo xtask install-hooks` by hand) |
| Lint what you changed | `cargo xtask check --changed --fast`: lints and static checks, no tests; the pre-commit hook runs it |
| All checks | `OREWYN_FULL_CHECK=1 cargo xtask check`, run on the latest main by one thread and by no other ([below](#merging-and-main)) |
| Merge a pull request | `cargo xtask merge <number>`. Run it right after you open every pull request that is ready, without waiting for CI: it merges, or turns on merge when ready |
| Check the workflows | `gh actions-lock --verify`, `actionlint` and `zizmor --persona pedantic .github` ([guide](docs/guides/github-actions.md#change-a-workflow)) |
| Write the manifest of `fallow` (after a change to a part's `orewyn.toml`; a merge conflict in it: keep either side and run this) | `cargo xtask manifest` |
| Write the permissions page (after a change to a command or a named permission; a new name also goes into `xtask/permissions.txt`) | `cargo xtask permissions` |
| Build | `cargo build --workspace` |
| Build the plugins | `cargo orewyn build` (in the root: every package, in `target/orewyn/`; `fallow.wasm` holds every plugin) |
| Start built packages in a released Orewyn, as the release does (by hand) | `.github/scripts/smoke.sh <Orewyn release folder> target/orewyn <Orewyn checkout>/data/vanilla` ([guide](docs/guides/github-actions.md#releases)) |
| Test a plugin you wrote tests for | `cargo orewyn test` in its folder, which builds the package first. It takes no name yet ([Orewyn#1778](https://github.com/orewyn/orewyn/issues/1778)). A test outside a plugin: `cargo nextest run -p <crate> --test it <new test>` (`--lib` for a unit test) |
| Move the SDK to its latest commit | `cargo update -p orewyn-sdk`, then install `cargo orewyn` of that commit |
| Lint | `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --all-features -- -D warnings` |
| Licences, advisories (by hand) | `cargo deny check` |
| Record vanilla for the cases of a part (by hand, accepts the EULA) | `cargo xtask record fallow-<part> --accept-eula` ([guide](docs/guides/recordings.md)) |
| See the three dimensions with the real client (by hand, accepts the EULA) | `cargo xtask client-check --accept-eula` ([guide](docs/guides/client-check.md)) |
| Benchmark world generation (by hand) | `cargo xtask bench-world-gen` ([guide](docs/guides/benchmarks.md)) |

## Rules

Most rules are enforced by `cargo xtask check` and the git hooks: formatting, clippy (`pedantic` and the lints of the [coding standards](docs/design/coding-standards.md), no unwrap/expect/panic, at most 80 lines and a complexity of 20 per function), no copied block of 12 lines, no `pub` item or dependency that nothing uses, the same lints in every crate, one version of each dependency, at most 250 lines per hand-written Rust file, conventional commit subjects, and a test in every `fix:` commit.

- Principles and engineering rules: [docs/design/principles.md](docs/design/principles.md). Coding standards, with the check behind each rule: [docs/design/coding-standards.md](docs/design/coding-standards.md). Read both before you write code.
- Security standards: [docs/design/security.md](docs/design/security.md).
- Write reusable code: before new code, search for code that does the job and extend it. Prefer a deterministic guard rail (a type, a lint, a check, a test) to a rule in prose.
- A flaky test is a bug: fix it. Never skip, ignore or weaken a test to make a check pass.
- An `#[allow]` needs `reason = "..."`. A new lint goes into `[workspace.lints]` of the root `Cargo.toml` and into the coding standards in the same commit; a crate never states its own lint table.
- A dependency is stated in `[workspace.dependencies]`; a crate takes it with `workspace = true`.
- A new integration test is a module in `tests/it/` of its crate, never a file of its own at the top of `tests/`.
- Keep files short: split modules early, nest them by topic, and share code through a module or crate instead of copying it.
- The code of one plugin lives in `plugins/`. It moves to `crates/` when a second plugin needs it, not before ([ADR-0012](docs/adr/ADR-0012-one-package-for-each-part.md)). `cargo xtask check` enforces it.
- A new crate needs a reason that a module cannot meet: another compile target, a proc-macro, a binary, or a user that must not link the rest.
- Fix a bug only after a regression test that fails because of it.
- Conventional commits on a branch, then a pull request, squash merged with `cargo xtask merge`. Each commit passes `cargo xtask check --changed --fast`, which the pre-commit hook runs. No hook runs tests. GitHub Actions runs the lints and every test that the change can break on each ready pull request, and every test on main after each push of code and once a night, in shards ([ADR-0044](docs/adr/ADR-0044-pull-requests-test-their-change-in-shards.md)). Nothing merges until the `Result` check passed ([ADR-0033](docs/adr/ADR-0033-a-merge-waits-for-the-result-check.md), [guide](docs/guides/github-actions.md#a-merge-that-github-refuses), [merging](docs/guides/github-actions.md#merging)). The thread that watches main runs the full check. Run only the tests you wrote in this change, by name: never the tests of the files you changed, the full check, the workspace or a whole crate. A change to documentation or templates alone needs no local checks. The one exception: in a plugin's folder `cargo orewyn test` takes no name yet ([Orewyn#1778](https://github.com/orewyn/orewyn/issues/1778)), so it runs that plugin's tests. A hook of agent sessions (`.claude/test-guard.sh`) refuses a wider run. Never use `--no-verify`.
- Fallow and Orewyn do not overlap. Survival and vanilla gameplay behaviour belongs here. [Orewyn](https://github.com/orewyn/orewyn) gives plugins the capabilities (SDK, hooks, protocol) to provide it and does not implement it itself, also when the client fixes what it does. Never add to Orewyn a behaviour that Fallow provides or could provide: open an Orewyn issue for the capability that is missing, and build the behaviour here. If it is unclear which side something is on, open a Decision issue first.
- Ask the owner before you change scope, acceptance criteria or the workspace layout.
- A pull request whose work is not finished is a draft. CI runs only on a ready one, so mark it ready when the work is done.
- Fail fast: if an approach does not work, stop, report the evidence and propose options.

## Definition of done

1. `cargo xtask check --changed --fast` passes, `Result` passed, and the pull request is merged with `cargo xtask merge`.
2. Behaviour changes have an integration test that asserts what a user observes.
3. Docs (`README.md`, `docs/`) change in the same commit as the behaviour.
4. Each decision has an ADR.

## Merging and main

One thread watches main; every other thread checks only what it changed.

- The watching thread runs `OREWYN_FULL_CHECK=1 cargo xtask check` on the latest `origin/main`, and again when main has moved. It runs nothing older than the latest main.
- When it fails, the failure is fixed in a pull request of its own. Merges are not paused while main is broken, but a pull request whose `Result` check fails because of main waits for the fix.

## Template

This repository was made with [copier](https://copier.readthedocs.io/). A change that every Orewyn Rust repository should have goes into the copier template, then comes here with `copier update`.

## Where documents go

| Kind | Place |
|---|---|
| Design, one topic per file | `docs/design/` |
| Decisions | `docs/adr/ADR-NNNN-title.md` from [the template](docs/adr/.TEMPLATE.md), with the next free number, cited "ADR-NNNN". A record belongs to this repository only and never refers to another repository's record |
| Background: problem, domain, constraints, research | `docs/context/` |
| Facts to look up: config, commands, formats, APIs; generated where possible | `docs/reference/` |
| Human guides (build, run, configure) | `docs/guides/` |
| How to report a flaw | `SECURITY.md` |
| Issue templates, one for each kind of change | `.github/ISSUE_TEMPLATE/` ([how to open an issue](CONTRIBUTING.md#issues)) |
| Purpose and API of a package with code of its own | `README.md` in its folder |
