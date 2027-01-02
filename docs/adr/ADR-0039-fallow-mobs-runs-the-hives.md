# ADR-0039. `fallow:mobs` runs the hives, when its config says so

Status: superseded by ADR-0686

## Context

orewyn lets a plugin take a bee into a hive and let it out, and `vanilla:hives` turns its own hives off. Only the provider of the minds learns that a bee wants to go in.

## Decision

- `fallow:mobs` runs the hives. It takes a bee in when the mind that it gave the bee says so, and claims the two hive blocks for the harvest and to learn where hives are.
- It runs them only with `hives = true` in its config, as `fallow:daylight` does for the day: the instance does not tell a plugin whether `vanilla:hives` is off.
- The bees and their time stay in the block entity. The plugin keeps only where the hives are, in memory, and finds them again from loaded chunks, placed blocks, random ticks and arriving bees.

## Consequences

- An admin sets two keys. With only one of them, time counts twice or hives stand still.
- A dispenser takes no honey until the instance lets a plugin act for it.
