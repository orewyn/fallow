# ADR-0032. Served chunks are decorated in the order they are asked for

Status: accepted. Replaces ADR-0014 and ADR-0018.

## Context

A feature writes into the chunks around the chunk that it decorates. With one step to `features`, the generator could give back only its own chunk, so it rebuilt for each chunk every decoration that reached it, and before those every decoration that came earlier in the colour order. A chunk asked alone took 84 decorations and 189 terrain chunks. orewyn now lets a step of a generator write the chunks around it, and asks for one order: of the writing steps that overlap, the chunk first in x then z goes first.

## Decision

- A chunk takes three steps: `carvers` (terrain and carvers), `features` (its decoration, which writes into the 8 chunks around) and `full` (the blocks that decoration marked are updated, and the chunk gets its final heightmaps, block entities, entities and structure data).
- A decoration reads and writes the chunks as the instance holds them, as vanilla does.
- What a later step needs and the blocks do not say is carried in the chunk, under `fallow:worldgen` in its opaque part: the biomes, the `_WG` heightmaps, the marked positions, the block entities, the notes of structure pieces and the entities.
- The copies of the plugin share nothing, and the plugin no longer asks for `host:cache/use`.

## Consequences

- A chunk asked alone takes 9 decorations and 25 terrain chunks, and each chunk of an explored area is made once.
- What a border holds depends on the order in which chunks were asked for, as in vanilla. One request on a new world gives the same chunks every time.
- The recordings that the tests compare with are those of vanilla decorating in x then z order.
- A chunk that is not finished is saved with what it carries, so it takes its next steps after a restart.
