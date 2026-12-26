# ADR-0014. The copies of the generator share their chunks

Status: accepted

## Context

The host runs `generate` on one copy of `fallow:world-gen` for each generation thread. Each copy has its own memory, so the undecorated chunks and decorations that one copy kept, the others computed again. orewyn gives the copies of a plugin a shared cache.

## Decision

- Undecorated chunks and decorations go through that cache as bytes. The plugin asks for `host:cache/use`.
- The generator reaches the cache through the trait `cache::Cache`, which the plugin implements with `orewyn::cache`. The library imports no host function for it, and a generator without a cache keeps its own values as before.
- A key is a hash of the dimension, preset, seed, `structures` setting and the world whose old chunks it blends with, then the kind and the position.
- A copy claims a value before it makes it. It first makes what nobody else makes, and only then waits.
- A copy with a cache keeps 128 undecorated chunks and 256 decorations of its own, an eighth of what it keeps without one.
- Blocks of an undecorated chunk and the noise biomes of its biome table go as runs of one value, and the blocks that a decoration wrote as runs with the gaps between them. Numbers take as few bytes as they need, so that the cache holds the chunks that a wide `pregenerate` comes back to. The jitters of a biome table are computed again.

## Consequences

A value that the generator keeps has a byte form, and a field added to one must be added to it: the writers name every field, so the compiler says when one is missing. The chunks do not depend on the cache: a missing value, or bytes that do not read, is computed again.
