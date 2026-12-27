# ADR-0036. The world generation benchmark builds Pumpkin from a pinned commit

## Context

World generation is also compared with Pumpkin, a Minecraft server in Rust. Its released builds move, so two runs could time different programs.

## Decision

`cargo xtask bench-world-gen --server pumpkin` builds one commit of Pumpkin with `cargo install --locked` and the stable Rust of `rustup`, and drives it like vanilla, with `forceload`.

## Consequences

The same commit gives the same program on every machine. The first run takes long to build it. A new Minecraft version needs a new commit in `xtask`.
