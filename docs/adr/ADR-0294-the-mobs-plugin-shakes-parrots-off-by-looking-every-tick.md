# ADR-0294. The mobs plugin shakes parrots off by looking every tick

## Context

Vanilla takes a parrot off a shoulder when its owner has fallen half a block, is in water or powder snow, sleeps, flies, spectates or is hit. Orewyn keeps and shows what sits on a shoulder, and a plugin puts it there and takes it off. A plugin reads no fall distance and no event says that a player entered water.

## Decision

`fallow:mobs` puts a tamed, standing parrot that touches its owner onto a shoulder from the batch of the minds. A timer of one tick looks at the players who carry one and takes it off: how far their feet have sunk without a break stands for the fall, and `orewyn:player/hurt` for the hit. Once a second it looks for players who carry a parrot that it does not know of, as after a reload or a restart.

## Consequences

- One mechanism covers a jump, a fall and a ledge, with no event for each.
- The cost grows with the riders, not the players, but for the look once a second.
- Walking down a slope that sinks the feet half a block without a flat tick shakes a parrot off, which vanilla does not.
