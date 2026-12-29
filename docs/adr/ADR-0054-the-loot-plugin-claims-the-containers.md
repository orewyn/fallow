# ADR-0054. The loot plugin claims the containers

Status: accepted

## Context

orewyn now lets a plugin claim the `loot` of containers. It asks the plugin before a container with a loot table is first used, and then rolls the loot, spreads it over the slots and gives the advancement trigger itself.

## Decision

- `fallow:loot` claims `loot` of every container block, cart and boat that can hold a loot table, and answers with the table, seed and luck of the container.
- The library keeps `fill_chest`, which fills a container before anyone uses it through `ctx.fill_loot`.

## Alternatives

- **Keep reacting to `orewyn:player/container-open`.** It reaches only a player's opening, and spreads the items over other slots than vanilla.

## Consequences

A container gets the loot of vanilla however it is first used. The library no longer exports the slot and spreading rules (`slots`, `twin`, `place`, `Unfilled`). The plugin asks for `host:blocks/behaviour`.
