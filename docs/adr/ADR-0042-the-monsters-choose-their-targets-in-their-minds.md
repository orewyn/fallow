# ADR-0042. The monsters choose their targets in their minds

## Context

orewyn picks no target for the mobs of a plugin. A monster goes for a player that it sees, and `MobWorld` gives a mind no ray, only whether a block is solid. The instance says whether a mob sees its target, but only once the mind has chosen it.

orewyn also runs the monster spawners, and a plugin cannot yet spawn a mob that belongs to the instance or turn off the spawners alone.

## Decision

A mind looks for players itself and walks the line from its eyes to theirs in steps of a quarter block. A solid block ends it. For a target that it has, it takes the sight that the instance reports.

The monster spawners stay in orewyn until a plugin can run them ([#444](https://github.com/orewyn/fallow/issues/444)).

## Consequences

No new host call is needed. A slab or a fence hides a player where vanilla's ray passes. A ray in `MobWorld` would end that.

A spawner brings mobs whose minds are the plugin's, so spawners work in a world of `fallow:mobs`.
