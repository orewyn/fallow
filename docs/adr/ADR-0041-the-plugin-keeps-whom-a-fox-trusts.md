# ADR-0041. The plugin keeps whom a fox trusts

## Context

A fox runs from players who do not sneak, but not from those it trusts, and a cub trusts the players who fed its parents. orewyn keeps one `tamed` flag for a mob, not who it trusts, and tells a mind neither who sneaks nor who fed it.

## Decision

The plugin reads who sneaks each tick and notes who clicks a fox. Before the minds choose, it sets each fox's `threat` to the nearest player that it runs from. It gives a cub that is new beside a couple the players who clicked them, and keeps them in vanilla's `Trusted` key of the cub's saved data.

## Consequences

The minds stay free of players' identities, and a world that vanilla saved keeps its foxes' trust. A click counts as feeding, and a player who starts to sneak frightens for one more tick.
