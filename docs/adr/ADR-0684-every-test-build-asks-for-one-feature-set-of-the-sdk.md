# ADR-0684. Every test build asks for one feature set of the SDK

## Context

Each plugin crate is tested by a `cargo` call of its own, and the test harness links the whole instance. The features of `orewyn-sdk` that name a world reach `orewyn-shared`, which the instance is built on. A crate asked for the world of its plugin and, for its tests, for `test` only, so the calls asked for different sets and the instance compiled again between them: Orewyn's crates were 191 build units over the 43 calls of a full run, and *Build the tests* took 45 minutes.

## Decision

In `[dev-dependencies]`, a crate that takes `orewyn-sdk` with `test` asks for every feature that any member asks of it. `cargo xtask check` holds this.

Only test builds change. With the third resolver of cargo, `cargo orewyn build` takes no feature of a dev-dependency, so each package keeps the world of its plugin.

One `cargo` call for all crates would do the same without the features. It is not used: a plugin that another one links is compiled there with `library`, which leaves out its module `plugin`.

## Consequences

The same 43 calls compile Orewyn's crates as 79 units. A native test build of a plugin of a world also sees what a block plugin sees, as `cargo clippy --all-features` already did. Code of a plugin that needs more than its world gives still fails in the build of its package.
