# ADR-0621. The totem of undying is a part of its own

## Context

Fallow owns the totem of undying. It saves players and mobs, so it belongs to no part that there is: hunger is about food and the mobs part runs minds.

## Decision

`fallow:totem` is its own part and replaces `vanilla:totem`. It cancels the death events with 1 health, and pays for the save in the next tick: it takes the totem, clears the effects and gives those of vanilla. A second death of the same holder before that tick takes the totem of the other hand.

## Consequences

A server can have the totem without any other part. The effects come one tick later than in vanilla, so a second blow in the same tick finds no absorption.
