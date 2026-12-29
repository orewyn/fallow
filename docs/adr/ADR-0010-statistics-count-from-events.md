# ADR-0010. Statistics are counted from the events of the SDK

Status: accepted; in part replaced by [ADR-0561](ADR-0561-statistics-count-from-what-orewyn-tells.md)

## Context

orewyn counts inside its kernel, where it sees every outcome. A plugin sees events, and some acts have none.

## Decision

- `fallow:statistics` counts an act in the `react` handler of its event, which runs only when the act happened. Time is counted each tick.
- A statistic that no event tells exactly is not counted. The list is in the [README of the part](../../plugins/fallow-statistics/README.md#what-is-not-counted). Nothing is guessed from a click or worked out again from orewyn's rules.
- Time is added each tick, not in batches, so a read of another plugin is current.

## Alternatives

- **Guess from `use-item` and `use-on-block`.** They say that a player clicked, not what came of it.
- **`orewyn:world/item-flow` for drops and crafts.** It merges stacks of one kind in a tick, and makes orewyn count every owner of items each tick.

## Consequences

With orewyn's counting off, the listed statistics stay at zero until orewyn has their events. Watching an event such as `pickup-item` makes orewyn hold the act back one tick.
