# ADR-0307. A brushed block settles in the tick of the plugin

## Context

A suspicious block that no brush touches loses its strokes again. Vanilla does this with the scheduled tick of the block, which is also what makes the block fall. A plugin that claims the scheduled ticks of a block takes them from Orewyn, falling included.

## Decision

`fallow:archaeology` claims only the held use of suspicious sand and gravel. It keeps the strokes in memory and settles the blocks in its own tick.

## Consequences

Falling stays with Orewyn. The strokes are not saved, as in vanilla, and a reload of the plugin forgets them: such a block keeps its `dusted` state until the next stroke.
