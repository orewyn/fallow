# ADR-0617. A chorus fruit is heard once the teleport happened

Status: accepted

## Context

An eaten chorus fruit teleports, with a sound and a trail of particles. Another plugin can cancel the teleport, and the call that asks for one does not say whether it happened.

## Decision

`fallow:hunger` asks for an ordinary teleport, keeps where it asked for, and plays the sound and the trail when it reacts to `orewyn:player/teleport` for that place. The cooldown starts with the meal, whatever happens to the teleport.

## Consequences

A cancelled teleport is silent. The sound comes a tick after the meal's effect, and a plugin that cancels sees the cause `Plugin`, not one of its own for the fruit.
