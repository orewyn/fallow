# ADR-0686. `fallow:mobs` runs the hives with no setting

Status: accepted

## Context

ADR-0039 made `fallow:mobs` run the hives only with `hives = true`, because Orewyn ran its own hives beside it. Orewyn no longer runs hives, so without the setting no bee goes into a hive and no hive gives honey.

## Decision

- `fallow:mobs` always runs the hives. The setting `hives` is gone.
- The rest of ADR-0039 stands: when a bee goes in, which blocks the plugin claims and where the bees are kept.

## Consequences

- A server with `fallow:mobs` has working hives. A config that still says `hives = true` changes nothing.
- A server cannot run the mobs of `fallow:mobs` with the hives of another plugin. A switch of their own, as the spawners have, would give that back.
