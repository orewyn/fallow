# ADR-0283. The plugin throws for the witches

## Context

A witch throws splash potions and drinks potions. A mind walks and attacks, but a mob's shot holds no potion, and a mind cannot read the health or the effects of anyone, or write an effect.

## Decision

A witch has the mind of a monster that never bites. The plugin, after the minds chose, stops its walk when it is in range, throws the potion as a projectile of no shooter, and runs its drinks. It reads the health, the fire and the effects of the witch from its data every 10 ticks. What it throws, drinks and how it aims are plain functions of the library.

## Consequences

The choices can be tested without an instance, and another plugin can link them. A potion names no shooter: it starts clear of the witch, a death by it names no witch, and the witch takes its full harm. Orewyn gives `spawn_projectile` only a player as the shooter.
