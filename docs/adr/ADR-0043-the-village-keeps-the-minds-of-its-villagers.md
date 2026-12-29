# ADR-0043. The village keeps the minds of its villagers

## Context

A villager needs to know more than orewyn tells a mind: the hour, its bed, its bell and that a bell rang. It also changes blocks: the doors on its way and the `occupied` state of its bed. The SDK's `Minds` owns each mind as a `MobMind` and gives no way back to it between ticks.

## Decision

A `Village` keeps the minds of the villagers, apart from `Minds`. In each `think` it tells a `Townsfolk` what it needs, ticks it and carries out what it did to blocks. It claims beds and bells as points of interest, one villager at a time. It asks for blocks and paths with its own `MobWorld`, a copy of the SDK's private one.

## Consequences

No new host call is needed. A villager's mind has no memory across a restart, and takes the nearest bed and bell again. The copy of the SDK's `MobWorld` goes when the SDK hands one out.
