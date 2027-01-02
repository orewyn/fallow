# GitHub Actions

Pull requests and main are checked by [`check.yml`](../../.github/workflows/check.yml). [`advisories.yml`](../../.github/workflows/advisories.yml) looks each day for a security advisory among the dependencies. [`codeql.yml`](../../.github/workflows/codeql.yml) looks each day for security flaws in the code of main. [`release.yml`](../../.github/workflows/release.yml) makes a [release](#releases) once a week. Why they are built this way: [ADR-0015](../adr/ADR-0015-github-actions-check-pull-requests.md), [ADR-0020](../adr/ADR-0020-only-the-tests-of-the-change-block-a-merge.md), [ADR-0034](../adr/ADR-0034-the-full-suite-runs-nightly.md) and [ADR-0044](../adr/ADR-0044-pull-requests-test-their-change-in-shards.md).

## Merging

A pull request merges when `Result` passed on its last commit. There is no merge queue ([ADR-0559](../adr/ADR-0559-pull-requests-merge-without-a-queue-and-main-runs-every-test.md)). `cargo xtask merge <number>` squash merges it, or turns on auto-merge while the checks still run. The run of a pull request has the tests of what it can break. Every test runs on main after each push of code, so a test that the pull request did not run, or two pull requests that pass alone and fail together, show there.

## The jobs

| Job | What it does |
|---|---|
| Gate | Refuses a pull request from a fork, a draft or one that conflicts with main, and decides whether the change needs tests: a change to documents that no test reads does not |
| Lint | `actions.lock` against the workflows, `actionlint` and `zizmor` on them, `cargo deny` without the advisories, `cargo xtask check --fast` (in a pull request with `--changed`), and the title of the pull request, which becomes the commit |
| Build the tests | `cargo xtask shards`: builds the plugins and the tests, and splits them into [shards](#the-shards). A pull request takes [the tests of its change](#which-tests-run), main and the night every test. On main it keeps the build for pull requests to start from |
| Tests (n of m) | One shard |
| Stop a run that cannot merge | In a pull request, when Lint failed: cancels the run |
| Result | Passes when Lint and the tests passed. It is the only job that can block a merge: the ruleset of main requires it and no other ([ADR-0033](../adr/ADR-0033-a-merge-waits-for-the-result-check.md)) |

A merge of documents that no test reads starts no job on main but Gate.

Every test runs on main after each push of code, and once a night, also without a new commit, and when someone starts the workflow by hand. No pull request runs it ([ADR-0559](../adr/ADR-0559-pull-requests-merge-without-a-queue-and-main-runs-every-test.md)). So a test that a pull request did not select shows on main after the merge.

## Which tests run

In a pull request, `xtask` reads them from the change and the code ([`impact.rs`](../../xtask/src/check/impact.rs)):

| Changed | Tests that run |
|---|---|
| Code or manifest of a package | Every test of that package, of each package that depends on it, and of each package whose tests name one of those, as `.sibling("fallow-world-gen")` does |
| A module of `tests/it` that no other module uses | That module |
| Anything else under `tests/` | Every test of that package |
| A document | None |
| Any other path, such as `Cargo.lock` or a workflow | Every test |

## The shards

`cargo xtask shards` lists the selected tests and gives each the time in `.config/test-times.toml`. Tests that take less than two minutes together run in the job that built them. More are split into one shard for each five minutes, eight at most, longest test first ([`plan.rs`](../../xtask/src/check/shards/plan.rs)). [`run-shard.sh`](../../.github/scripts/run-shard.sh) runs one from the built tests, without compiling.

A pull request runs at most four shards at once, and its first failed test ends them. On main and at night every test runs.

After many tests were added or changed speed, write the times again from a run of every test: `cargo xtask test-times <run id>`.

The jobs that run tests need the `cargo orewyn` of the SDK's commit and Minecraft's data. [`sdk.sh`](../../.github/sdk.sh) makes both and the cache keeps them. A new commit of the SDK compiles only the tool again; the data is made again for a new version of Minecraft, or when the SDK changed how it extracts it. GitHub can delete the cache while a shard waits for a runner. The shard then runs `sdk.sh` itself, which takes longer but does not fail it.

CI runs only on a pull request that is ready. On a draft every job is skipped but `Result`, which fails: a skipped job counts as passed, and it would stay the answer for that commit while the run of the ready pull request starts. Marking a draft ready starts the run, and turning a pull request into a draft ends the one that goes on.

A pull request of a stack, whose base is another branch, runs the same checks, and they judge only its own change ([ADR-0051](../adr/ADR-0051-stacked-pull-requests-are-checked.md)). When the one below it has merged, GitHub points it at main, and its `Result` stays. Every test then runs on main.

A new push to a pull request ends its older run, and so does its merge. On main a job waits only for the same job of an earlier commit, and of those that wait only the latest runs. `Result` runs in pull requests, not after a merge.

Lint and Build the tests start from the build of main, which main keeps in a cache named by its commit. [`keep-built.sh`](../../.github/scripts/keep-built.sh) gives each file that did not change the time it had at that build, so cargo compiles only the others again. They are slow after a change that everything depends on. No job compiles with incremental state, and the test programs are stripped of their symbols, so a crash in a test on GitHub shows no function names ([ADR-0701](../adr/ADR-0701-the-build-of-main-is-lean-and-kept.md)). A job starts from nothing when the build it restored has grown past 30 GB, and its log says the size. It keeps a build only from a job that passed. The nightly run restores no build.

[`toolchain.sh`](../../.github/scripts/toolchain.sh) names the toolchain of `rust-toolchain.toml` in `RUSTUP_TOOLCHAIN`. A dependency can carry a toolchain file of its own, which would otherwise pick the compiler for that crate.

GitHub keeps 10 GB of caches for a repository and deletes the others by last use. So main keeps only its newest build: `Delete older builds` deletes the rest. It is the only job of the check that may write, and it runs no code of the repository.

## Releases

[`release.yml`](../../.github/workflows/release.yml) makes a GitHub release each Friday at 05:00 in London, in winter and summer time, after Orewyn's release of 01:00. GitHub can start it some minutes late. A week without a change and without a new Orewyn release has no release.

**Orewyn.** A package runs only in the Orewyn whose SDK built it. So the release takes the SDK of the newest [Orewyn release](https://github.com/orewyn/orewyn/releases), whatever `Cargo.lock` pins, and the notes name that release ([ADR-0677](../adr/ADR-0677-a-release-runs-in-the-newest-orewyn-release.md)). Before it publishes, [`smoke.sh`](../../.github/scripts/smoke.sh) starts the program of that Orewyn release with `fallow.wasm`: it must answer a server list ping, and its log must hold no error. When the code needs a newer Orewyn than the release, the build fails: start the release by hand after Orewyn's next one.

**The commit.** It takes the newest commit of main whose tests passed in [`check.yml`](../../.github/workflows/check.yml). When main is broken, that is an older one, and what came after waits for the next release.

**The version.** [`release.sh`](../../.github/scripts/release.sh) reads the labels of the pull requests merged since the last release, as they are at that moment. The biggest change decides:

| Change | In v0 | After v1 |
|---|---|---|
| Label `breaking` | Minor | Major |
| Label `feature` | Patch | Minor |
| Any other label, or none | Patch | Patch |

No label takes v0 to v1. To make the first v1 release, add a file `VERSION` to the root of the repository that holds `1`. The next release is then v1.0.0, whatever changed. After it the file means nothing, so delete it.

**The notes.** One line for each commit: its title, and a link to its pull request. A commit without a pull request links to itself.

**The files.** `fallow.wasm`, which holds every part, the package of each part as `fallow-<part>.wasm`, and `SHA256SUMS`. The examples are not released. A package is WebAssembly, so one file runs on every system that Orewyn runs on. The versions in the plugin manifests are not those of the release.

**By hand.** **Actions**, **Release**, **Run workflow** makes a release of main at once. With *dry run* it builds everything and publishes nothing: the version and the notes are in the summary of the run, and the files are its artifacts. A run on another branch is always a dry run.

When a run fails, nothing is published. Start it again by hand after the fix. GitHub can refuse a release of an older commit when a workflow changed after it: start it again once the tests of the newest commit have passed.

## Before the repository is public

The SDK is a git dependency on [orewyn/orewyn](https://github.com/orewyn/orewyn), and the workflows have no credentials. That repository must be public first.

These settings are what keeps others from starting a run. A pull request can change a workflow file, so the check in the workflow alone is not enough.

1. **Settings, Actions, General, Approval for running fork pull request workflows from contributors**: *Require approval for all external contributors*. GitHub's default asks only for a person's first contribution.
2. **Settings, Actions, General, Actions permissions**: allow the actions of the owner and of GitHub. Turn on *Require actions to be pinned to a full-length commit SHA*: the lockfile meets it.
3. **Settings, Actions, General, Workflow permissions**: read only. Turn off *Allow GitHub Actions to create and approve pull requests*.
4. **Settings, Actions, Policies**: add an active policy whose actors are the role Write and above and `dependabot[bot]`, and whose events are `pull_request`, `push`, `schedule` and `workflow_dispatch`.
5. **Settings, Advanced Security**: turn on private vulnerability reporting ([SECURITY.md](../../SECURITY.md) sends people there), secret scanning with push protection, and Dependabot alerts. Leave the default setup of CodeQL off: it scans every pull request, and GitHub refuses the findings of `codeql.yml` while it is on.

GitHub offers some of these only once the repository is public. Set the rest first, and those straight after.

6. Start *Check* on main once (**Actions**, **Check**, **Run workflow**), before any pull request does. It fills the caches that every pull request reads.
7. **Settings, Rules, Rulesets**: for `main`, block deletions and force pushes and require a pull request. Require the status check `Result` from the source GitHub Actions, so that a merge waits for the checks. Do not require the branch to be up to date.
8. Do not require a merge queue. Under **Settings, General**, allow auto-merge and squash merging.

## A merge that GitHub refuses

`cargo xtask merge` merges only after `Result` passed on the last commit of the pull request, and turns on auto-merge before that. Fix what failed and push. A pull request with a merge conflict gets no run: merge main into its branch first. When a failure of main fails the check, the pull request waits for the fix. The pull request that fixes main passes, because it is checked as merged into main.

## A pull request from a fork

`Gate` is skipped and `Result` fails, whoever approves the run. Read the change, the build scripts and the workflows first of all, then push it to a branch of this repository, where it is checked:

```sh
git fetch origin pull/<number>/head
git push origin FETCH_HEAD:refs/heads/fork-<number>
```

## Change a workflow

- Name an action by its full version, such as `actions/checkout@v7.0.1`, then run `gh actions-lock` and commit the change to [`actions.lock`](../../.github/workflows/actions.lock) with it. The [lockfile](https://docs.github.com/en/actions/concepts/security/workflow-dependency-lockfiles) holds the commit of each action, and the runner refuses an action that it does not name. Install the command once: `gh extension install github/gh-actions-lock`. Never edit the lockfile by hand.
- Read the diff of `actions.lock` as you read code: a changed `commit` is what runs next, and a changed `owner_id` or `repo_id` means that another repository answers to the name.
- Dependabot opens a pull request with new versions and their lock entries once a week, a week after their release.
- A tool is a line in [`install-tool.sh`](../../.github/scripts/install-tool.sh) with its address and checksum.
- Call the standard actions directly: this repository has no actions of its own.
- Give a job `permissions` of its own, and check out with `persist-credentials: false`.
- Pass a title, a branch name or any other text of a pull request through `env`, never inside `run`.
- Put no Mojang data and no secret in an artifact or a log: both are public.
- Run `actionlint` and `zizmor --persona pedantic .github` before you push.
