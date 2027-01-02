# ADR-0712. `fallow:daylight` runs with no setting

## Context

`fallow:daylight` ran the day and the beds only with `run = true` and `sleep = true`, from the time when Orewyn ran its own. Orewyn no longer runs either, so a server with the plugin and no config had a day that stood still and beds that did nothing.

## Decision

The plugin runs both. A config switches either off with `run = false` or `sleep = false`.

## Consequences

Adding the plugin is enough. A server whose own plugin runs a day or beds now sets the switch to `false`, or both run.
