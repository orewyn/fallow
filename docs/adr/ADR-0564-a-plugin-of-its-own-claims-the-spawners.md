# ADR-0564. A plugin of its own claims the spawners

## Context

The spawners move from Orewyn to `fallow-mobs`. A plugin runs them by a claim of `block-entity-tick`, which its manifest states. Orewyn's spawners rest on every claimed block, whatever the config of the plugin says. The hives have a setting, `hives = true`. A setting for spawners would, when off, leave nothing running them.

## Decision

The claim is on `fallow:mobs/spawners`, a plugin of its own that runs while it is installed. `[plugins] "fallow:mobs/spawners" = false` removes the claim, and Orewyn's spawners run again.

## Consequences

An admin who installs the mobs gets the spawners of Fallow with no setting. `fallow:mobs/<name>` now names one table that is no mob. Every table of the package also asks for `host:entities/read`.
