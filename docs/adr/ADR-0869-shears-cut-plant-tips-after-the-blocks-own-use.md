# ADR-0869. Shears cut plant tips after the block's own use

## Context

Vanilla's shears stop the tip of kelp or of a vine as a use of the item, which follows the block's own use. So a standing player who clicks cave vines with berries picks them, and a sneaking player cuts them. A claim of `use` is passed by for a sneaking player.

## Decision

`fallow:growth` takes the use of shears on the four tips through `orewyn:player/use-item-on-block` and cuts in its next tick. It names its item and blocks, so no other use waits for it. Orewyn refuses two plugins of one band that set one field for one item, so `fallow:block-uses`, which sets the cost of the same event, names its axes, hoes, shovels and potion.

## Consequences

The tip stops one tick later. Shears in the off hand cut nothing, as Orewyn raises the event for the main hand. A tool that `fallow:block-uses` learns goes into its `items` too.
