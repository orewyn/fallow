# ADR-0026. Random sequences are kept on a world named by a setting

## Context

`/random` keeps its sequences over a restart, seeded by the seed of the world. They belong
to the instance, not to one world. A plugin can keep what lasts on a world or in the shared
database. The database answers in a later tick, and a draw answers at once. A plugin cannot
ask which world is the default one (orewyn/orewyn#2121).

## Decision

`fallow:commands/random` keeps the sequences as a stored value on one world, and seeds them
with its seed: the world that its setting `world` names, else `orewyn:world`, the default
world of an instance with no world table.

## Consequences

- An admin whose default world has another name sets `world`. Until then a draw from a
  sequence answers with an error that says so. A draw that names no sequence still works.
- The sequences last as long as the values of that world: an Anvil world that is not
  read-only. They are one value of at most 32 KiB.
- A plugin that links the library has its own sequences under its own key.
