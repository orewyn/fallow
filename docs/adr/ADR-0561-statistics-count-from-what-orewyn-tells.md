# ADR-0561. Statistics are counted from the events that tell what a player did

Status: accepted. Replaces what [ADR-0010](ADR-0010-statistics-count-from-events.md) says about acts and about what stays at zero.

## Context

The SDK now has events that orewyn raises where its own counting counts, also with that counting off, such as `orewyn:player/used` and `orewyn:player/hurt`. They hold no act back.

## Decision

- `fallow:statistics` counts an act from these events, not from the events that can cancel it.
- Moves and time are counted as before, from `orewyn:player/move` and each tick.

## Consequences

The plugin counts what orewyn counts, except `leave_game` for the players who are online when the instance stops. The functions of the library take the new events, so a plugin that linked the old ones changes its calls.
