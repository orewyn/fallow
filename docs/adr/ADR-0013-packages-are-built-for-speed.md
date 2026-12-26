# ADR-0013. Packages are built for speed

Status: accepted

## Context

The release profile built packages for size, with `opt-level = 3` for two crates by name. The allocator, `libm` and `serde_json` were left out, and a new dependency of the generator would be too. World generation is the slowest thing that fallow does.

## Decision

The release profile has `opt-level = 3` for every package, one code generation unit, and the README builds with `--release`. `cargo xtask check` holds both.

## Consequences

Packages are larger. No package of one part can be built for size.
