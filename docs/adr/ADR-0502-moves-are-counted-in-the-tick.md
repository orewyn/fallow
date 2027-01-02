# ADR-0502. The moves of a tick are counted together

## Context

`fallow:statistics` counted each move as it came, with a call for the stance, one for the blocks and one for each counter. A counter cannot be written later than the tick: the statistics screen, a scoreboard and other plugins read it at any time.

## Decision

`Counter::moved` only keeps the move. `Counter::tick` counts all moves of the tick, with the stance that it asks anyway and one look at the blocks of each world. A player who is leaving is counted at once, at `orewyn:player/quit`, since no statistic of theirs can be written at the next tick.

The time counters stay one call for each counter and player. The calls that take many players at once cost the tick more than these do, because the host takes their lists apart byte by byte.

## Consequences

A walking player costs about half as much. A plugin that links the library and has no tick calls `Counter::write_moves` once a tick, and every plugin calls `Counter::leaving` at `quit`.
