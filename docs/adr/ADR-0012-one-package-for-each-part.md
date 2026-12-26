# ADR-0012. One package for each part

Status: accepted

## Context

[ADR-0005](ADR-0005-the-layout-of-the-parts.md) gave each of twenty parts a library in `crates/` and a plugin in `plugins/`. Most held no rules, so the repository was forty packages of the same few lines. The owner asked for plugins to be in `plugins/`, with `crates/` only for code that plugins share.

## Decision

- A part is one package, `plugins/fallow-<part>`, package `fallow-<part>`: its manifest, `src/plugin.rs` and its rules.
- `crates/` holds only code that two or more plugins share. `cargo xtask check` enforces it.
- A part keeps [ADR-0002](ADR-0002-one-plugin-and-one-library-for-each-part.md)'s use as a library: with the feature `library` it has no plugin, so another package can link its rules.
- `plugins/fallow` compiles each `src/plugin.rs` with `#[path]`, as before. It depends on a part only when that part's `plugin.rs` calls its rules, and such a part declares `extern crate self as fallow_<part>`, so the same path names them in both packages.

## Alternatives

- **Two packages nested in one folder of `plugins/`.** Keeps the forty packages.
- **Give up linking the rules.** Plugins of other authors could no longer take one vanilla feature.

## Consequences

Half as many packages. A plugin that links rules must name the feature `library`; without it the build fails on a second export. A workspace build turns the feature on for a part that another member links, so build one plugin with `-p`, as `cargo orewyn build` does.
