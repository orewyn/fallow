# ADR-0255. A floating monster drifts and shoots from its mind

## Context

A ghast walks nowhere: it has no goals and no path. It shoots one fireball at a time, and dies of one that a player hits back, which is far more than the hit does.

## Decision

- `Floater` is the numbers of a monster that floats, and `FloatMind` drifts, faces and shoots by them. It names no mob. Orewyn flies the fireball, turns it and explodes it.
- `fallow:mobs` decides `orewyn:world/entity-damage` and raises what a floating monster takes of its own fireball, when a player sent it.

## Consequences

- The plugin sets the damage of that event, so another plugin that sets it too must be ordered with it.
- A floating monster does not share the volley of a hovering one, which walks and chooses by goals.
