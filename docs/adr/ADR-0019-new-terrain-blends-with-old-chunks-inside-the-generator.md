# ADR-0019. New terrain blends with old chunks inside the generator

## Context

A world that an older version generated has terrain that the current generator would not make, so new chunks next to it end in cliffs and cut biomes. Vanilla blends each new chunk with the old chunks within 7 chunks of it. A status plan that loads those neighbours for every chunk of every world would be far too costly.

## Decision

- The storage says which stored chunks are old, and the generator reads them as it needs them. A world whose storage holds no old chunks does not blend.
- An old chunk with its features is never decorated again: decoration of the chunks around it reads its stored blocks.
- A chunk that the old version left half made, with terrain and no features, keeps its terrain and is decorated. Where its terrain meets new terrain, its fluids and leaves get scheduled ticks, as in vanilla.
- The surface heights that blending computes for an old chunk go back to the storage, which saves them with the chunk.
- A chunk that cannot be read for blending counts as new, so one broken chunk fails alone.

## Consequences

- The output depends on the old chunks in the storage. It stays the same on any copy of the generator, since a stored old chunk is not generated again.
- A half made chunk that was decorated and saved counts as finished, so what its features put into a chunk beside it is missing if that chunk is generated later.
- Structures of new chunks are placed by the current generator, also next to old chunks.
