# ADR-0044. The merge queue runs every test, in shards

## Context

A merge queue group ran the suites of the changed packages only, so a change that broke a package which depends on them showed in the nightly run. The suites ran one after another on one runner: a group took about 45 minutes, of which the suite of `fallow:mobs` was 22. A group that could no longer merge ran to its end. This changes [ADR-0020](ADR-0020-only-the-tests-of-the-change-block-a-merge.md) and [ADR-0034](ADR-0034-the-full-suite-runs-nightly.md).

## Decision

- A ready pull request runs the tests of its change, and its group in the merge queue runs every test, on what will merge.
- The tests of a change are read from the change and the code. A changed package runs every test of its own, of each package that depends on it, and of each package whose tests name one of those, which is how a test loads a plugin. A changed test module that no other module uses runs alone. A path that no rule knows runs every test.
- One job builds the plugins and the tests, and `cargo xtask shards` splits the tests into at most eight shards of about five minutes, longest test first, by the times in `.config/test-times.toml`. Tests that take less than two minutes together run where they were built. A pull request runs at most four of them at once, to leave runners to the queue.
- Each plugin is built with the environment that `cargo orewyn build` names for it, so its tests run as under `cargo orewyn test`, but with nextest.
- In the merge queue the first failed shard ends the others. There and in a pull request a failed `Lint` cancels the run, and `Gate` refuses a pull request that conflicts with main.
- The nightly run uses the same jobs with every test, and every shard reports.

## Consequences

- Nothing merges that breaks a test. A test that a pull request did not select shows in the queue, not before.
- A group takes the time of its build and of its slowest shard, and more runners.
- The times age. A test that the file does not know runs, but is balanced badly, until someone writes the file again with `cargo xtask test-times <run>`.
- A test that loads a plugin without naming its package is not selected in a pull request. The queue still runs it.
