# i0106. Served chunks are decorated in 16 colours

Status: accepted

Replaces the order of [orewyn's ADR 0370](https://github.com/orewyn/orewyn/blob/main/docs/adr/0370-served-chunks-are-decorated-once-in-a-colour-order.md). The rest of it stands: each chunk is decorated once, after every earlier one within 2 chunks, so a chunk is the same whatever is asked for first.

## Context

With 9 colours a served chunk needs up to 84 other decorations and the terrain of 189 chunks, and about a second when it is far from any other. No order of those 9 colours needs fewer.

## Decision

Chunks have 16 colours, by `x mod 4` and `z mod 4`, with these turns (rows are `x mod 4`):

| `x mod 4` \ `z mod 4` | 0 | 1 | 2 | 3 |
|---|---|---|---|---|
| 0 | 2 | 15 | 14 | 3 |
| 1 | 5 | 8 | 9 | 6 |
| 2 | 7 | 10 | 11 | 4 |
| 3 | 1 | 12 | 13 | 0 |

A computer search over repeating orders of periods 4, 5, 8 and lattices up to 16 found none that needs less.

## Whether vanilla can make these chunks

Read from the code of 26.4.1. `FEATURES` needs `TERRAIN` of the 8 chunks around, and no `FEATURES` of any neighbour. `ServerChunkCache.getChunk(x, z, FEATURES, true)` therefore decorates that one chunk, on top of whatever its neighbours hold. Calling it chunk by chunk in the order above is a run of vanilla that writes what this order writes. It was not run against a server. A player's requests are for whole squares of chunks, so ordinary play does not make this exact pattern, and did not make that of the 9 colours either.

## Consequences

A served chunk needs at most 52 other decorations and the terrain of 96 chunks. Pregeneration makes less too, since its border is narrower.

Where the features of two chunks meet, blocks can differ from those of earlier versions. A world made before has a seam of that kind between its old and new chunks.
