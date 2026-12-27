# ADR-0024. Boss bars are kept on a world named by a setting

## Context

`/bossbar` keeps its bars over a restart, and the bars belong to the instance, not to one
world. A plugin can keep what lasts on a world or in the shared database. The database
answers in a later tick, and its permission lets the plugin read the tables of every other
plugin, which the package `fallow` would then ask for as a whole. A plugin cannot ask which
world is the default one (orewyn/orewyn#2121).

## Decision

`fallow:commands/bossbar` keeps the bars as a stored value on one world: the world that its
setting `world` names, else `orewyn:world`, the default world of an instance with no world
table. It reads them when first needed and holds them in memory, because a write reaches the
world at the end of the tick.

## Consequences

- An admin whose default world has another name sets `world`. Until then `/bossbar` answers
  with an error that says so.
- The bars last as long as the values of that world: an Anvil world that is not read-only.
- The bars of an instance are one value of at most 32 KiB. A change past that is refused.
- A plugin that links the library has its own bars under its own key.
