# ADR-0045. The plugin keeps whom a fox trusts

## Context

A fox runs from players who do not sneak, but not from those it trusts, and a cub trusts the players who fed its parents. orewyn keeps one `tamed` flag for a mob, not who it trusts, and tells a mind neither who sneaks nor who fed it.

## Decision

The plugin reads who sneaks each tick and notes who stands by a fox when it falls in love. Before the minds choose, it sets each fox's `threat` to the nearest player that it runs from. It gives a cub that is new beside a couple those players, and keeps them in vanilla's `Trusted` key of the cub's saved data.

## Consequences

The minds stay free of players' identities, and a world that vanilla saved keeps its foxes' trust. The nearest player with something in hand counts as the one who fed, and a player who starts to sneak frightens for one more tick.
