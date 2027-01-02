# ADR-0868. The mobs plugin spawns the phantoms

## Context

Which mob spawns where belongs to Fallow. Orewyn has a phantom spawner that it removes once a plugin spawns phantoms. A mob that despawns can only be spawned from the blocks of a world, and a timer has none.

## Decision

`fallow:mobs` spawns the phantoms of the worlds that name it. A timer picks the players, and asks with `visit` for the blocks under which the phantoms appear. The setting `phantoms_after` is the ticks without sleep before they may come, 72,000 as in vanilla.

## Consequences

The phantoms despawn as other spawned mobs do. Those that appear together stand a block apart, as Orewyn lets no spawned mob appear inside another. While an Orewyn still has its spawner, a world gets phantoms from both, unless `phantoms_after` is set so high that the plugin spawns none. A server can also let them come sooner or later, and the tests do so to keep their runs short.
