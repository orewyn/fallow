# ADR-0031. A thrown eye of ender is an entity of the plugin

## Context

orewyn throws no eyes of ender. A structure search runs beside the tick and answers later, and a plugin's entity stays where the plugin puts it.

## Decision

`fallow:portals` takes the eye and spawns it when the search for a stronghold is answered, so a click with no stronghold to be found costs nothing. It steers the entity itself with vanilla's rule, one teleport a tick on a timer. At the end the core gets the item to drop and keeps it.

## Consequences

- The throw comes some ticks after the click.
- The eyes in the air are in the plugin's memory: a reload forgets them, and the next timer removes what it left behind.
- A test sees the trigger only through an advancement, which [`examples/explorer`](../../examples/explorer) adds: no vanilla advancement asks for it.
