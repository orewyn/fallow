# ADR-0007. The plugin fills a chest as it opens

Status: superseded by [ADR-0054](ADR-0054-the-loot-plugin-claims-the-containers.md)

## Context

orewyn keeps the loot engine and calls a chest's table when the chest is first used, unless `vanilla:loot` is off. The public SDK has no hook before that use and no call that fills a container as vanilla does. A plugin reacts to `orewyn:player/container-open`, reads block entities, rolls a table with a seed and writes block entities.

## Decision

- `fallow:loot` reacts to the opening of a container, after the plugins have decided on it. The open screen is updated in the same tick.
- The items and the removal of the loot table are one write of the block entity, so no item is left out or doubled when something else fills the chest in the same tick.
- The library spreads the stacks over the slots by vanilla's rule with a random source of its own, seeded by the loot seed and the place.

## Alternatives

- **`host:inventory` `set-container`, then a write of the block entity without the table.** Two writes that undo each other when the order or the content is not what the plugin read.
- **Wait for the SDK to fill a container.** Opening, the case of the issue, works without it.

## Consequences

A chest holds the items of vanilla's roll of its seed, in other slots than on a vanilla server. What vanilla does beyond the first opening by a player waits for the SDK: a chest broken, emptied by a hopper or in a minecart before anyone opened it, the luck of the player and the advancement for the loot.
