# ADR-0022. Recordings come from the console and the saved world of vanilla

Status: accepted

## Context

A part is held to recordings of the vanilla server, and needs a command that makes them. The repository holds no Java programs but the chunk recorder ([ADR-0016](ADR-0016-no-vanilla-dumps.md)).

## Decision

- `cargo xtask record <part> --accept-eula` runs the unchanged vanilla server, types commands on its console and reads the blocks from the region files that it saves. It runs no code inside the server.
- A part keeps its cases and recordings in `tests/vanilla/`, and its tests play them on a real instance. The code that plays them stays in `fallow-growth` until a second part needs it.

## Alternatives

- **A Java program that calls the server's classes.** It can tick one block and click as a player, but it is what ADR-0016 keeps out.
- **A client of the protocol that joins the server.** It can click as a player, but the recorder would depend on the whole of orewyn for its client, not on the SDK.

## Consequences

The recorder has no player. A use of an item is bone meal from a dispenser or a block set at a face, and a random tick is a tick of many random ticks in which the neighbours tick too. A case that needs more needs a new step in the recorder. Recordings of hunger, which came from a player, cannot be made again with it.
