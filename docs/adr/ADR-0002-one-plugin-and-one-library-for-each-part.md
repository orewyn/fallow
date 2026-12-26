# ADR-0002. One plugin and one library for each part

Status: superseded by [ADR-0012](ADR-0012-one-package-for-each-part.md) (the two crates of each part)

## Context

The owner asked for vanilla survival as optional plugins, one for everything and one for each part, and for each part to be usable as a library by plugins that need some vanilla features but not all.

## Decision

- Twenty parts, listed in [the plugins and libraries](../design/plugins.md), and `fallow` with all of them.
- A part does one thing that an admin would turn on or off as a whole. A name that only groups things, such as nature, progress or treasure, is a sign that it is several parts. Single mobs and commands are child IDs, such as `fallow:mobs/zombie`, not plugins of their own.
- Each part is a library crate and a thin plugin crate. A package can export its plugin once, so a library with the exports in it could not be linked into another plugin.
- The libraries depend on the orewyn SDK only.

## Alternatives

- **A package for each mob and block family.** Dozens of files to install and version for a choice that a toggle makes.
- **One library for everything.** A plugin that wants one goal of a mob would compile the terrain noise.
- **Parts call each other directly.** Then they could not be installed alone.

## Consequences

Two crates for each part, and one more package to build. The library API is public, so a change to it is a change for other authors.
