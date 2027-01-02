# ADR-0284. The mobs plugin reads light for its minds and chooses spider jockeys by UUID

## Context

A spider starts no hunt in the light, and one spider in a hundred carries a skeleton. A mind is told neither the light where its mob stands nor how its mob came to be.

## Decision

The plugin reads the light of the mobs that care, once for a batch, and marks those that stand in it, as it marks whom a mob sees. The minds stay free of host calls.

The UUID of a new spider decides whether it is a jockey, and a tag on the spider keeps a second skeleton from it.

## Consequences

No event for every new entity is needed, and no new contract. A summoned spider, or one of a saved world, can become a jockey, which in vanilla it cannot.
