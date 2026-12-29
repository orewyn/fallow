# ADR-0049. The golems have a sentry mind and errands in the plugin

## Context

Iron and snow golems go for monsters, which the minds of the animals do not: they turn on whoever hurts them. Part of what a golem does also needs the instance: a repair reads its health and changes it, a village is offended by a hit on a villager, and a snow golem reads its biome and writes snow. A mind sees one mob and writes nothing.

## Decision

A golem has a sentry mind: an animal's walk and look around a choice of foe, with a fling or a thrown snowball as its attack. It names no mob, so another one can use it. The plugin does the rest before and after the minds choose. It gives a villager a health in the mob types, so that it can be hurt, and hears of the hit by `orewyn:world/entity-damage`.

## Consequences

The animals and their numbers stay as they are. A villager of a world with `mobs = "fallow:mobs"` can be hurt and die. Gestures of a golem, the arm it swings and the poppy it offers, need an entity event that orewyn does not give a plugin yet.
