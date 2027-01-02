# ADR-0229. Command blocks read power with the redstone rules

## Context

Command blocks belong to `fallow:commands`. Orewyn runs no command block, and it does not say whether a block has a signal. Vanilla's rules for that are in `fallow-redstone`.

## Decision

`fallow:commands/command-blocks` claims the three command blocks and links `Rules` of `fallow-redstone`, which answers whether a neighbour gives a position a signal. It does not call the plugin `fallow:redstone`, so each part still runs alone. A command block keeps what it needs between ticks in its block entity, with vanilla's keys and two of its own, which say why a tick is on its way.

## Consequences

Command blocks work also without `fallow:redstone`, for the signals that blocks keep in their state. The plugin reads vanilla's data, so it needs raised limits as `fallow:redstone` does. It does not know the output of a comparator, which `fallow:redstone` keeps in memory, so a powered comparator counts as a full signal.
