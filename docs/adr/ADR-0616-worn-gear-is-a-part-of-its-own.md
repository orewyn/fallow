# ADR-0616. What worn gear gives is a part of its own

## Context

A turtle helmet gives Water Breathing, which belongs to Fallow. It is no part that there is: hunger is about food, the totem about death, and neither crafting nor block uses is about what a player wears.

## Decision

`fallow:equipment` is its own part. It holds what worn gear gives its wearer, starting with the turtle helmet. It looks at the players on every tick and gives the effect through the public SDK.

## Consequences

A server can have the turtle helmet without any other part. Orewyn keeps the protection of the gear.
