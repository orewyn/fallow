# ADR-0048. Attribute changes are kept on the player

## Context

Vanilla saves what `/attribute` changes. The instance forgets the base values and modifiers
that a plugin set when the player leaves, and those of a mob when it unloads. A plugin can
store a value in the data of a player, but nothing tells it when a mob loads again.

## Decision

`fallow:commands/attribute` keeps what it changed of a player in the player data and sets it
again at `orewyn:player/join`. Changes of a mob are not kept.

## Consequences

- A change of a player lasts as long as the player data.
- Health above 20 is cut to 20 at the join, before the maximum is set again.
- A change of a mob ends when it unloads, until the instance saves it.
