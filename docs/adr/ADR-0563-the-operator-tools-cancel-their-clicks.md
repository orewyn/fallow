# ADR-0563. The operator tools cancel their clicks

## Context

Orewyn runs the debug stick and the click on a light block. It runs them after the block's own use, and only when that use took nothing. A plugin hears a click before the block is used, and a decide handler changes nothing.

## Decision

`fallow-operator-tools` cancels each dig with the debug stick, each click on a block with it and each click on a light block. It does what was clicked in its next tick.

## Consequences

Orewyn does neither of the two while the plugin runs, with no `[plugins]` key. A change shows one tick later. A block with a use of its own is not used by a right click with the debug stick, until a plugin can act after that use.
