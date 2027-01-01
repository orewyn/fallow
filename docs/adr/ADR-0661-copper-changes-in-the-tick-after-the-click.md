# ADR-0661. Copper changes in the tick after the click

## Context

Honeycomb and an axe on copper are decided in `orewyn:player/use-item-on-block`. The advancements `wax_on` and `wax_off` ask for the block as it was when the item was used, and Orewyn raises them when it applies the decision.

## Decision

`fallow:copper` takes the use with its cost and changes the blocks in its next tick. A second click on the same block in the same tick is decided against the change that still waits, so it pays only for what it changes.

Other plugins set the cost of that event for other items, such as the debug stick. Orewyn refuses two plugins of one band that set one field, so `fallow:copper` declares the `cosmetic` band.

## Consequences

The advancements work. The blocks change one tick later. The player who clicks gets the sound and particles from its own client and from the plugin, until a plugin can leave a player out of them. Each part that takes uses of items needs a band of its own, and there are only four.
