# ADR-0448. Villager offers follow the data packs

## Context

[ADR-0038](ADR-0038-the-villager-plugin-runs-the-trade.md) draws the offers of a villager from the files of the vanilla data, so a data pack that changes the trades of a profession changes nothing. Orewyn gives a plugin the files of the data packs with `host:data-packs/read`.

## Decision

- `trade_set`, `villager_trade` and their tags are read from the vanilla data and then from each data pack, lowest first. The highest file of a trade or a set wins. The files of a tag add up, and one with `"replace": true` takes the place of those below it.
- `draw` takes a reader that gives every file at a path. `copies` is the one of the game.
- This replaces only what ADR-0038 says about where the offers come from and what a data pack changes of them.

## Consequences

- A villager that has drawn its offers keeps them; a pack changes what is drawn from then on.
- A plugin does not see the `filter` of a data pack, so a vanilla trade that a filter hides still counts.
- A pack's file that does not parse stops the draw of the level that reads it.
- `fallow-mobs` asks for `host:data-packs/read`.
