# ADR-0035. The world generation benchmark times pinned Java servers

## Context

World generation is compared with vanilla and Paper. Scripts kept outside the repository did it, so a comparison was hard to repeat, and two of them could run different builds of Paper.

## Decision

`cargo xtask bench-world-gen --server` times the Java servers itself. Vanilla is the server that the SDK's vanilla data comes from, with `forceload`. Paper is one build with Chunky, both pinned by SHA-256 in `xtask`. Their samples are kept by version, build, workers and size, and a later run takes them from there.

## Consequences

One command compares speed and, with `--parity`, the saved worlds. A new Minecraft version needs a new Paper build in `xtask`. Kept samples hold for one machine: after a move to another one, they are measured again by deleting the files.
