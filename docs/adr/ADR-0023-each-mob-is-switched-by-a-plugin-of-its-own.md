# ADR-0023. Each mob is switched by a plugin of its own

## Context

`fallow:mobs` provides the one mob contract of a world, so it runs every mob. An admin turns one mob off by the ID `fallow:mobs/<name>`, as each command has its own ID. One provider cannot be split over plugins.

## Decision

Each mob has a `[[plugin]]` table `fallow:mobs/<name>` with no handlers. `fallow:mobs` asks which plugins run when orewyn asks what its mobs are, and answers for the mobs whose switch runs.

## Consequences

An admin uses `[plugins]`, as for every other part. A change applies at the next start, as orewyn asks once. Each switch loads a copy of the component.
