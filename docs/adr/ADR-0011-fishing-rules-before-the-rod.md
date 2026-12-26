# ADR-0011. The rules of fishing come before the rod

Status: accepted

## Context

The bobber stays in orewyn, because arenas pull players with it. The public SDK tells a plugin nothing about it, lets no plugin mark it as bitten or hear it being reeled in, rolls a loot table without a tool, luck, open water or biome, and cannot drop an item or an experience orb.

## Decision

- The library `fallow-fishing` holds the rules that need no host call: the wait and the bite, open water, and what a catch brings besides its items. The caller passes what surrounds the line and a random source.
- The plugin `fallow:fishing` stays without handlers until the SDK has the bobber. orewyn keeps its own fishing until then.

## Alternatives

- **The plugin throws an entity of its own for each use of a rod.** A second bobber beside orewyn's, and two catches for one rod.
- **Wait for the SDK.** The rules do not depend on how orewyn offers the bobber.

## Consequences

A server with fallow fishes as without it. The issue stays open until the plugin catches.
