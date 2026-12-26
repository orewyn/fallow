# i0006. One generator plugin for all dimensions

Status: accepted

## Context

An instance takes one plugin that provides `orewyn:world-gen/api`, so three plugin IDs `fallow:overworld`, `fallow:nether` and `fallow:end` could not all run in one instance.

## Decision

`fallow:world-gen` generates the overworld, the Nether and the End. The height and sky light of a chunk say which one it is of. The code moved from orewyn without a change to what it computes; only what a plugin has no `std` for changed (locks, files, float functions), and the SIMD noise kernel, which a component cannot use, is gone.

The package `fallow` asks for the permissions of every part in each of its tables, because one component holds the imports of all parts.

## Consequences

A custom dimension type with the height of a vanilla one gets that dimension's generator. Structures, the spawn point and the presets wait for [orewyn#1529](https://github.com/orewyn/orewyn/issues/1529).
