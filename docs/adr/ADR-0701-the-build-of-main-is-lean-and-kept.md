# ADR-0701. The build of main is lean and kept

## Context

Lint and *Build the tests* restore the build of main, and `keep-built.sh` deleted it when `target` was over 16 GB, without a word. The build of the tests had grown to 23 GB, so every run downloaded it, deleted it and compiled every dependency again. Without incremental state and symbols the steps of *Build the tests* still leave 15 GB, of which the test programs are 6.5 GB.

## Decision

- No job of the check compiles with incremental state, and the test programs are stripped of their symbols, as in orewyn/orewyn.
- A job starts from nothing past 30 GB. `keep-built.sh` says the size that it found.
- `trim-built.sh` is removed: it dropped only old incremental state.

The test programs stay in the cache: a package that a change does not touch is then not linked again.

## Consequences

A crate of the workspace that changed is compiled whole. A crash in a test on GitHub shows no function names; a local run does. The caches have new names, so the first build of main after this change starts from nothing and holds nothing of the old profile.
