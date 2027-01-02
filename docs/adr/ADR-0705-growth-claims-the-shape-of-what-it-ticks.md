# ADR-0705. Growth claims the shape of what it ticks

## Context

Vanilla gives a block its scheduled tick from a change beside it: leaves count their distance to a log, sugar cane and kelp find that their support is gone, and coral finds that it is dry. Orewyn scheduled those ticks from rules of growth of its own, which it removes.

## Decision

`fallow:growth` claims `shape` for every block to which it gives a scheduled tick, and schedules that tick itself. It also claims `placing` for those that vanilla ticks when they are set, but not for leaves and kelp: the claim would take from Orewyn the flow of the water in a waterlogged one. Taking a claimed shape from Orewyn, it also turns a part of a growing plant into its head or body, ages a bamboo stalk and breaks coral without a floor or wall. A claimed shape also takes Orewyn's breaking of what lost its support, so growth does that for the blocks it claims, among them kelp and the vines.

## Consequences

Growth needs no rule of Orewyn for its ticks. Each change beside a claimed block, such as a leaf, calls the plugin. No other plugin can claim those pairs.
