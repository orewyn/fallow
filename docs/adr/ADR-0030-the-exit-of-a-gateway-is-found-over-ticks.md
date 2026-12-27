# ADR-0030. The exit of an end gateway is found over several ticks

## Context

Vanilla finds the exit of a new end gateway at once: it generates the chunks on the way out as it reads them. A plugin cannot. A chunk that it keeps loaded arrives in a later tick, and a fetch of a chunk generates nothing. orewyn lets a traveller wait at a gateway with no exit for 60 seconds.

## Decision

- `fallow:portals` reacts to `orewyn:world/gateway`, in worlds of the End only.
- The search is a function of chunk copies. It stops at the first chunk that it does not have. A timer keeps that chunk loaded, copies it and runs the search again.
- The search and the island are vanilla's. For a seed, the way back stands where the vanilla server puts it, which a test holds.
- The island and the frame of a gateway are in `crates/fallow-end`, which the generator and the portals both build. The portals do not link the generator.

## Consequences

- The traveller waits while the chunks are generated, where vanilla stops the tick.
- A plugin holds at most 256 chunks, so only about six searches run at once, and others wait.
- A reload forgets an open search. The next entry after the wait starts it again.
