# ADR-0009. The hunger plugin keeps exhaustion and its timers itself

Status: accepted

## Context

`[plugins] "vanilla:hunger" = false` stops orewyn's exhaustion, healing, starving and feeding. A plugin can read and set health, food and saturation, and hears `orewyn:player/exertion` and `consume-item`. No call reads or sets exhaustion or the heal timer.

## Decision

`fallow:hunger` keeps them in memory, per player, and writes only what changed. The effects of food stay with orewyn.

## Consequences

A rejoin or a reload starts exhaustion and the timer at zero. A call for exhaustion in the SDK removes that.
