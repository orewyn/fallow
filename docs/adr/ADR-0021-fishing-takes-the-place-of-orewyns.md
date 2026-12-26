# ADR-0021. The fishing plugin takes the place of orewyn's

Status: accepted

Supersedes: [ADR-0011](ADR-0011-fishing-rules-before-the-rod.md)

## Context

The SDK now tells a plugin of a cast and a reel, reads the bobber, rolls a catch for it and marks its bite.

## Decision

- `fallow:fishing` runs the fish of a cast line with the rules of its library. The instance turns `vanilla:fishing` off.
- It runs on a timer of one tick, only while a line is out.

## Alternatives

- **A tick system.** The host runs one only for a plugin that declares a query, and it would run while nobody fishes.

## Consequences

With `vanilla:fishing` on, orewyn and the plugin both bite.
