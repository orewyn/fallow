# ADR-0018. Served chunks are decorated once, in a colour order

## Context

Features write into the 3 by 3 chunks around the chunk that they decorate and read what is there, so the blocks at a chunk border depend on the order of decoration. Vanilla uses the order in which its generation tasks run, so one seed has no single right answer there.

## Decision

- A chunk has one of 9 colours, by `x mod 3` and `z mod 3`, and every chunk of a colour is decorated before any of the next. Chunks of one colour are 3 apart and never touch the same chunk. The colours go in the order `0, 1, 2, 4, 5, 3, 7, 6, 8` of `(x mod 3) * 3 + z mod 3`: of all 9! orders, it needs the fewest decorations for one chunk, 84.
- A decoration is a value. It depends only on the seed, its position, the terrain of its 3 by 3 chunks and the earlier decorations within 2 chunks. It keeps no state from an earlier call. A served chunk is its terrain plus the changes of the 9 decorations around it, in order.

## Consequences

- A served chunk is the same whatever was asked before and however many copies of the generator run.
- Each chunk of an explored area is decorated once. The edge costs more: the first chunk of a world needs 84 decorations.
- Whatever decoration writes into a chunk must be part of its changes, or a served chunk loses it.
- The order is not the one that a vanilla server would have used for the same requests.
