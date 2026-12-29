# ADR-0560. The portals plugin runs travel

## Context

Travel through portals and the search for the partner portal are vanilla survival behaviour. Orewyn raises `orewyn:player/portal` and can leave the travel to a plugin with `"vanilla:portals"` off.

## Decision

`fallow:portals` reacts to `orewyn:player/portal` and goes where the plugins settled. It keeps the chunks of the destination loaded, searches the points of interest, builds a portal when there is none, and moves the player. It searches for one traveller at a time, so that players who go together share the portal that is built.

It reacts and does not cancel, so that a cancel or another destination of a third plugin still holds.

## Consequences

- An admin turns `"vanilla:portals"` off beside the plugin.
- A travel takes some ticks more than in vanilla.
- A travel that is open is lost on a reload.
