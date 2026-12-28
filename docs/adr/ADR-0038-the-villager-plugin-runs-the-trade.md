# ADR-0038. The villager's plugin runs the trade

## Context

orewyn turns its villager trade off with `vanilla:trading` and lets a plugin open the trade screen on any villager. A server must be able to run fallow's trade whatever provides the mobs of a world, and to turn it off alone.

## Decision

- `fallow:mobs/villager` holds the trade. It is a plugin with code, unlike the switches of the other mobs, as a villager has no mind yet.
- The offers, level and experience stay in vanilla's keys of the villager. The rules keep an offer's compound as it is and change only its uses.
- The offers are drawn from the files of the vanilla data with `host:vanilla-data`.
- The two vanilla advancements of trading are granted by name.

## Consequences

- A world that vanilla or orewyn saved keeps its trades, and keys of an offer that the rules do not read stay.
- A data pack changes neither the offers nor the advancements of a trade.
- The permissions of `fallow-mobs` grow for every plugin in its package.
