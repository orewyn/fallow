# ADR-0677. A release runs in the newest Orewyn release

## Context

A package runs only in the Orewyn whose SDK built it, because the contracts of Orewyn change in v0 without a new version. Fallow v0.1.0 was built with a commit of Orewyn that was 27 commits older than Orewyn v0.1.0, and no part of it loaded.

## Decision

- A release is built with the SDK of the newest Orewyn release, whatever `Cargo.lock` pins on main.
- Before a release is published, the program of that Orewyn release starts with `fallow.wasm`. It must answer a server list ping and log no error.
- A new Orewyn release is a reason for a new Fallow release, also when Fallow did not change.
- The release runs after Orewyn's each week.

## Consequences

- The newest releases of both run together, from the time that Fallow's release ends.
- Between a release of Orewyn and the next one of Fallow, the newest pair does not run.
- When main of Fallow needs more than the Orewyn release has, there is no Fallow release until Orewyn's next one.
- The test joins no player, so it finds what fails at the start and in the first ticks only.
