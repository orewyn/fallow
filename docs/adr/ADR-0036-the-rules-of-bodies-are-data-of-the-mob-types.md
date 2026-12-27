# ADR-0036. The rules of bodies are data of the mob types

## Context

In a world whose mobs are a plugin's, orewyn applies only the rules that the plugin gives in `MobType`. Without them, nothing breeds, is tamed or sheared, grazes or lays.

## Decision

- `Kind::mob_type` gives each animal the rules of vanilla 26.4.1, built from its `Animal` and its type name. The library exports them, so another plugin can change one.
- `mob_types` also lists each sheared type that has no mind, or whose mind is off, with only its shearing rule.

## Consequences

- Turning a mob off stops its mind, not what shears take from it.
- A bogged and a snow golem are in `types`, though the part does not run them.
- The rules are asked once at load, so a plugin cannot change them while it runs.
