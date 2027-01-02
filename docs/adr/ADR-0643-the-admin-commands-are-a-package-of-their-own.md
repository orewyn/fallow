# ADR-0643. The commands that operate the instance are a package that `fallow` leaves out

## Context

`/op`, `/ban` and `/whitelist` need the permission `host:access/write`. A package is one component, and each of its plugins has the permissions of all of them.

## Decision

The commands that operate the instance are the part `fallow-admin`, with the IDs `fallow:commands/<name>`. The manifest generator of `fallow` and the check that `fallow` includes every part leave it out.

## Consequences

An admin installs `fallow-admin.wasm` beside `fallow.wasm`, and needs it to become an operator without editing files. No other part of Fallow can change who may join or operate.
