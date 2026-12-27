# ADR-0029. The plugins are compiled with WebAssembly SIMD

## Context

World generation is bound by the CPU, and a plugin was built without the 128 bit SIMD of WebAssembly, which the host runs.

## Decision

`.cargo/config.toml` sets `-C target-feature=+simd128` for `wasm32-wasip2`, and `cargo xtask check` holds it. The compiler vectorises what it can; no kernel is written by hand. A hand-written kernel that blends four rows of a noise column at once was measured, once with plain arrays and once with the `core::arch::wasm32` instructions, and made chunks no faster: the four rows gather their corners from cells that can differ, which costs what the blend saves.

## Consequences

World generation takes about 5% less CPU, and the chunks are the same: the compiler does not reorder or fuse float operations. A kernel is worth another try only with a measurement in the plugin, not natively.
