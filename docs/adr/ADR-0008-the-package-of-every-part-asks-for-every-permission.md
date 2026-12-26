# ADR-0008. The package of every part asks for every permission

Status: accepted

## Context

`fallow.wasm` is one component with every plugin ID ([ADR-0005](ADR-0005-the-layout-of-the-parts.md)). Its imports are those of all parts together, and `cargo orewyn build` wants each plugin ID of a package to request the permission of every import.

## Decision

In `plugins/fallow/orewyn.toml`, each table equals the part's own table, except that `permissions.request` holds the permissions of all parts. `cargo xtask check` enforces that.

## Alternatives

- **Every part's own manifest asks for all of them.** An admin who installs one part would approve what it never calls.
- **A component for each part in one package.** A package holds one component.

## Consequences

An admin of `fallow.wasm` approves the same list for each plugin ID. A part that adds a permission adds it to every table of the package.
