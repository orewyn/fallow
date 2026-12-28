# GitHub Actions

Pull requests, a merge queue and main are checked by [`check.yml`](../../.github/workflows/check.yml). [`advisories.yml`](../../.github/workflows/advisories.yml) looks each day for a security advisory among the dependencies. [`codeql.yml`](../../.github/workflows/codeql.yml) looks each day for security flaws in the code of main. Why they are built this way: [ADR-0015](../adr/ADR-0015-github-actions-check-pull-requests.md), [ADR-0020](../adr/ADR-0020-only-the-tests-of-the-change-block-a-merge.md), [ADR-0034](../adr/ADR-0034-the-full-suite-runs-nightly.md) and [ADR-0044](../adr/ADR-0044-the-queue-runs-every-test-in-shards.md).

## The merge queue

A public repository can require GitHub's merge queue for `main` (step 7 below). The queue puts each pull request on top of main and of those ahead of it, runs `check.yml` again for the event `merge_group`, and merges when `Result` passes there. A pull request runs the lints and [the tests of its change](#which-tests-run), and its group in the queue runs every test, on what will merge. The first failure in the queue ends the run, so it shows that failure and may show no other. A failing `Result` takes the pull request out of the queue. `gh api repos/{owner}/{repo}/issues/<number>/timeline` then lists the event `removed_from_merge_queue`.

`cargo xtask merge` sees the queue in the rules of main. It adds the pull request to the queue, or turns on auto-merge while the checks still run. Without a queue it squash merges at once.

## The jobs

| Job | What it does |
|---|---|
| Gate | Refuses a pull request from a fork, a draft or one that conflicts with main, and decides whether the change needs tests: a change to documents that no test reads does not |
| Lint | `actions.lock` against the workflows, `actionlint` and `zizmor` on them, `cargo deny` without the advisories, `cargo xtask check --fast` (in a pull request with `--changed`), and the title of the pull request, which becomes the commit |
| Build the tests | `cargo xtask shards`: builds the plugins and the tests, and splits them into [shards](#the-shards). A pull request takes [the tests of its change](#which-tests-run), the merge queue and the night every test. On main it only builds, for the queue to start from |
| Tests (n of m) | One shard |
| Stop a run that cannot merge | In a pull request and in the merge queue, when Lint failed: cancels the run |
| End replaced queue runs | In the merge queue and on main: cancels every `merge_group` run whose queue branch is gone. GitHub leaves such a run going when the queue replaces its group, and it holds runners that pull requests wait for ([ADR-0041](../adr/ADR-0041-the-check-ends-replaced-queue-runs.md)) |
| Result | Passes when Lint and the tests passed. It is the only job that can block a merge: the ruleset of main requires it and no other ([ADR-0033](../adr/ADR-0033-a-merge-waits-for-the-result-check.md)) |

A merge of documents that no test reads starts no job on main but Gate.

Every test runs once a night on main, also without a new commit, and when someone starts the workflow by hand ([ADR-0034](../adr/ADR-0034-the-full-suite-runs-nightly.md)).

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

A pull request runs at most four shards at once.

In the merge queue the first failed test ends its shard and the other shards. In a pull request and at night every test runs.

After many tests were added or changed speed, write the times again from a run of every test: `cargo xtask test-times <run id>`.

The jobs that run tests need the `cargo orewyn` of the SDK's commit and Minecraft's data. [`sdk.sh`](../../.github/sdk.sh) makes both and the cache keeps them. A new commit of the SDK compiles only the tool again; the data is made again for a new version of Minecraft, or when the SDK changed how it extracts it.

CI runs only on a pull request that is ready. On a draft every job is skipped but `Result`, which fails: a skipped job counts as passed, and it would stay the answer for that commit while the run of the ready pull request starts. Marking a draft ready starts the run, and turning a pull request into a draft ends the one that goes on. The merge queue is not affected, as a draft cannot enter it.

A new push to a pull request ends its older run, and so does its merge. On main a job waits only for the same job of an earlier commit, and of those that wait only the latest runs. `Result` runs in pull requests and in a merge queue, not after a merge.

Lint and Build the tests start from the build of main, which main keeps in a cache named by its commit. [`keep-built.sh`](../../.github/scripts/keep-built.sh) gives each file that did not change the time it had at that build, so cargo compiles only the others again. They are slow after a change that everything depends on. [`trim-built.sh`](../../.github/scripts/trim-built.sh) first drops the compiler's state of the build before the last, which nothing reads. Main starts from nothing when its build has grown past 16 GB. It keeps a build only from a job that passed. The nightly run restores no build.

[`toolchain.sh`](../../.github/scripts/toolchain.sh) names the toolchain of `rust-toolchain.toml` in `RUSTUP_TOOLCHAIN`. A dependency can carry a toolchain file of its own, which would otherwise pick the compiler for that crate.

GitHub keeps 10 GB of caches for a repository and deletes the others by last use. So main keeps only its newest build: `Delete older builds` deletes the rest. It and `End replaced queue runs` are the only jobs of the check that may write, and neither runs code of the repository.

## Before the repository is public

The SDK is a git dependency on [orewyn/orewyn](https://github.com/orewyn/orewyn), and the workflows have no credentials. That repository must be public first.

These settings are what keeps others from starting a run. A pull request can change a workflow file, so the check in the workflow alone is not enough.

1. **Settings, Actions, General, Approval for running fork pull request workflows from contributors**: *Require approval for all external contributors*. GitHub's default asks only for a person's first contribution.
2. **Settings, Actions, General, Actions permissions**: allow the actions of the owner and of GitHub. Turn on *Require actions to be pinned to a full-length commit SHA*: the lockfile meets it.
3. **Settings, Actions, General, Workflow permissions**: read only. Turn off *Allow GitHub Actions to create and approve pull requests*.
4. **Settings, Actions, Policies**: add an active policy whose actors are the role Write and above and `dependabot[bot]`, and whose events are `pull_request`, `merge_group`, `push`, `schedule` and `workflow_dispatch`.
5. **Settings, Advanced Security**: turn on private vulnerability reporting ([SECURITY.md](../../SECURITY.md) sends people there), secret scanning with push protection, and Dependabot alerts. Leave the default setup of CodeQL off: it scans every pull request, and GitHub refuses the findings of `codeql.yml` while it is on.

GitHub offers some of these only once the repository is public. Set the rest first, and those straight after.

6. Start *Check* on main once (**Actions**, **Check**, **Run workflow**), before any pull request does. It fills the caches that every pull request reads.
7. **Settings, Rules, Rulesets**: for `main`, block deletions and force pushes and require a pull request. Require the status check `Result` from the source GitHub Actions, so that a merge waits for the checks. Do not require the branch to be up to date.
8. To merge through a queue, turn on *Require merge queue* in the same ruleset: merge method *Squash*, *Only merge non-failing pull requests* on, a build concurrency above 1, and a status check timeout longer than your slowest run. Under **Settings, General**, allow auto-merge and squash merging.

## A merge that GitHub refuses

Without a merge queue, `cargo xtask merge` fails until `Result` passed on the last commit of the pull request. Wait for the run to end, fix what failed, and merge again. With a queue, it turns on auto-merge instead; fix what failed and push. A pull request with a merge conflict gets no run: merge main into its branch first. When a failure of main fails the check, the pull request waits for the fix. The pull request that fixes main passes, because it is checked as merged into main.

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
