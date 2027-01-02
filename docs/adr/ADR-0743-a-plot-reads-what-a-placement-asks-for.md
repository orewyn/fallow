# ADR-0743. A plot reads what a placement asks for

## Context

Saplings, bone meal on grass, jigsaw blocks and `/place` run features of world generation on a plot of the running world. The plot copied every block of its chunks first, and compared every block afterwards: 147,456 reads twice for one tree that changes a few hundred blocks.

A plot cannot hold a reference to the view of the world and read from it in the middle of a placement. The generator's regions have the same type and are shared between threads, and the view that the host gives is not.

## Decision

A plot starts with no block. A read of a block that it does not hold notes the block and answers void air. After the placement, the plot takes back its writes, reads the noted blocks with their cube of 4 blocks a side from the world, and places again with the same seed. The first placement that notes nothing saw what a full copy would have shown it, and its writes are the changes.

## Consequences

A placement costs what it touches: an oak reads about 700 blocks. It runs twice or more, so it must depend on nothing but the blocks and its seed, which `Plot::place` asks with an `FnMut` that makes its random numbers itself. A placement that discovers one cube after another in a chain runs once for each.
