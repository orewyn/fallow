# Contributing to Fallow

## Before you start

- Read [docs/design/principles.md](docs/design/principles.md) and [docs/design/coding-standards.md](docs/design/coding-standards.md), which lists the coding rules and the check behind each.
- For agent sessions, [AGENTS.md](AGENTS.md) is the entry point.

## Making a change

1. Run `cargo xtask check --changed --fast` once. It installs the git hooks, which run the fast checks of what you changed before each commit.
2. Make the change.
3. Update the docs in the same commit when behaviour changes. Record decisions as ADRs in `docs/adr/`.
4. No hook runs tests. Run the tests you wrote first, by name: `cargo nextest run -p <crate> --test it <new test>` (`--lib` for a unit test); in a plugin's folder `cargo orewyn test` takes no name yet ([Orewyn#1778](https://github.com/orewyn/orewyn/issues/1778)), so it runs that plugin's tests. GitHub Actions runs every test that the change can break on each pull request, and every test on main after each push of code and once a night. It checks a pull request from a branch of this repository, which merges only when the `Result` check passed; one from a fork is checked after a maintainer has read it ([guide](docs/guides/github-actions.md)). Tests need [cargo-nextest](https://nexte.st) (`cargo install cargo-nextest --locked`).
5. Write commit messages as [Conventional Commits](https://www.conventionalcommits.org/), for example `feat(api): add paging`. A `fix:` commit must include a regression test that fails without the fix.
6. Open a pull request and squash merge it with `cargo xtask merge <number>`, which waits while the full check fails on main. While the checks still run, it turns on auto-merge.

## Issues

Open an issue from a template in [.github/ISSUE_TEMPLATE/](.github/ISSUE_TEMPLATE/). The template sets the issue type and the change label, and the label says what the change means for the next version.

| Template | Type | Label | Version after v1 |
|---|---|---|---|
| Feature | Task | `feature` | Minor |
| Bug | Bug | `fix` | Patch |
| Performance | Task | `performance` | Patch |
| Security | Task | `security` | Patch |
| Docs | Task | `docs` | Patch |
| Internal | Task | `internal` | Patch |
| Decision | Decision | | |

- An issue carries exactly one of these labels and the milestone that names the goal it serves. A milestone never names a version.
- A pull request carries the label of its issue: the weekly [release](docs/guides/github-actions.md#releases) reads the labels of pull requests. In v0 every change raises the patch version, but `breaking` the minor version.
- Add `breaking` to a pull request when a user must change something to upgrade. An issue takes it only when the break is the point of the issue.
- A Decision holds a question that stops work. Mark the issues that wait for it as blocked by it.
