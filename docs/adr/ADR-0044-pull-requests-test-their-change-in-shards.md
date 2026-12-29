# ADR-0044. Pull requests test their change and main every test, in shards

## Context

A pull request ran the suites of the changed packages only, so a change that broke a package which depends on them showed on main. The suites ran one after another on one runner: a run took about 45 minutes, of which the suite of `fallow:mobs` was 22. This changes what a pull request tests in [ADR-0559](ADR-0559-pull-requests-merge-without-a-queue-and-main-runs-every-test.md).

## Decision

- The tests of a change are read from the change and the code. A changed package runs every test of its own, of each package that depends on it, and of each package whose tests name one of those, which is how a test loads a plugin. A changed test module that no other module uses runs alone. A path that no rule knows runs every test.
- One job builds the plugins and the tests, and `cargo xtask shards` splits the tests into at most eight shards of about five minutes, longest test first, by the times in `.config/test-times.toml`. Tests that take less than two minutes together run where they were built.
- A pull request runs at most four shards at once. Its first failed shard ends the others, a failed `Lint` cancels its run, and `Gate` refuses one that conflicts with main.
- Main, the nightly run and a run by hand use the same jobs with every test, and every shard reports.
- Each plugin is built with the environment that `cargo orewyn build` names for it, so its tests run as under `cargo orewyn test`, but with nextest.

## Consequences

- A break of a dependent package is found before it merges, and a change to a shared crate or to the SDK runs every test.
- A run takes the time of its build and of its shards, and more runners.
- The times age. A test that the file does not know runs, but is balanced badly, until someone writes the file again with `cargo xtask test-times <run>`.
- A test that loads a plugin without naming its package is not selected in a pull request. The run on main finds what it breaks.
