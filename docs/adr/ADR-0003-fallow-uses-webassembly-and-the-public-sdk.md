# ADR-0003. fallow is WebAssembly on the public SDK

Status: accepted; [ADR-0004](ADR-0004-every-part-runs-as-webassembly.md) has the measurements

## Context

The code that moves here is native today and runs inside the instance. As a plugin it could be WebAssembly like every other, or native code that is linked into a build of orewyn.

## Decision

fallow is WebAssembly and uses only what every plugin author can use. Its rules are plain libraries that also compile natively, so their tests can run without an instance.

## Alternatives

- **Native.** Faster, but an admin cannot add it to an instance, it cannot reload, a crash takes the instance down, and it ties fallow to internal traits of orewyn.

## Consequences

- fallow proves that the SDK is enough to build vanilla survival. Each gap becomes a capability for everyone.
- It costs speed: 2 to 3.5 times the native time ([ADR-0004](ADR-0004-every-part-runs-as-webassembly.md)).
