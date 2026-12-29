# ADR-0055. The manifest of every part is generated

Status: accepted

## Context

`plugins/fallow/orewyn.toml` repeated the tables of every part by hand, thousands of lines that each change to a part wrote twice. Parts without rules were packages of the same few lines.

## Decision

- `cargo xtask manifest` writes `plugins/fallow/orewyn.toml` from the manifests of the parts, in the order of the parts table. It copies each table as written, but that it requests the permissions of all parts ([ADR-0008](ADR-0008-the-package-of-every-part-asks-for-every-permission.md)). `cargo xtask check` refuses a file that differs from what it writes.
- A part has a package only once it has rules. Until then it is a row of "Parts to come" in [the plugins and libraries](../design/plugins.md#parts-to-come), and `fallow` has no ID for it.

## Consequences

A table is written once. A merge conflict in the generated file is settled by writing it again. The file stays in git, because `cargo orewyn build` reads it. `plugins/fallow/src/lib.rs` is still written by hand: two lines for a part. An admin cannot name a part to come in a config until it arrives.
