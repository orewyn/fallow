# i0103. The copies of the generator share their chunks

Status: accepted

## Context

The host runs `generate` on one copy of `fallow:world-gen` for each generation thread. Each copy has its own memory, so the undecorated chunks and decorations that one copy kept, the others computed again. orewyn gives the copies of a plugin a shared cache ([orewyn ADR i1712](https://github.com/orewyn/orewyn/blob/main/docs/adr/i1712-the-copies-of-a-plugin-share-a-cache.md)).

## Decision

- Undecorated chunks and decorations go through that cache as bytes. The plugin asks for `host:cache/use`.
- The generator reaches the cache through the trait `cache::Cache`, which the plugin implements with `orewyn::cache`. The library imports no host function for it, and a generator without a cache keeps its own values as before.
- A key is a hash of the dimension, preset, seed, `structures` setting and the world whose old chunks it blends with, then the kind and the position.
- A copy claims a value before it makes it. It first makes what nobody else makes, and only then waits.
- A copy with a cache keeps 128 undecorated chunks and 256 decorations of its own, an eighth of what it keeps without one.
- Blocks of an undecorated chunk go as runs of one state. A biome table goes as its noise biomes, and its jitters are computed again.

## Consequences

A value that the generator keeps has a byte form, and a field added to one must be added to it: the writers name every field, so the compiler says when one is missing. The chunks do not depend on the cache: a missing value, or bytes that do not read, is computed again.
