# ADR-0005. The layout of the parts

Status: superseded by [ADR-0012](ADR-0012-one-package-for-each-part.md)

## Context

[ADR-0002](ADR-0002-one-plugin-and-one-library-for-each-part.md) gives each part a library and a plugin, and one package all of them. Cargo wants the names of the packages of a workspace to differ, and the code of a plugin must be compiled into two packages without being written twice.

## Decision

- `crates/fallow-<part>` is the package `fallow-<part>`, the name a plugin author writes. The plugin of the part is `plugins/fallow-<part>`, package `fallow-<part>-plugin`, so its file is `fallow-<part>-plugin.wasm`. The package of everything is `plugins/fallow`, package `fallow`.
- A plugin is `src/plugin.rs` of its part. `plugins/fallow` compiles each one with `#[path]` and exports them all with `orewyn::export!`.
- `cargo xtask check` holds the manifest of `plugins/fallow` to the tables of the parts, each part to the "Needs" column of the parts table, a library to no plugin crate, and every dependency to no orewyn repository but orewyn's.

## Alternatives

- **The plugin package keeps the name `fallow-<part>` and the library takes another.** Every plugin author would write the longer name.
- **`plugins/fallow` depends on the plugin crates.** Each of them exports its plugin, and a package can export once.
- **A generated manifest and `lib.rs` for `plugins/fallow`.** A generator to keep, for two files that change when a part arrives.

## Consequences

A new part is two crates, a table and two lines in `plugins/fallow`, and the check names what is missing.
