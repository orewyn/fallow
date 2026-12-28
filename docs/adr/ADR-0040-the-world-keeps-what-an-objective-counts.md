# ADR-0040. The world keeps what an objective counts

## Context

The scoreboard is that of the instance. It knows whether an objective is a trigger, but it counts no other criterion and does not give one back to a plugin. `/scoreboard objectives add` takes criteria such as `deathCount`, `health` and `minecraft.mined:minecraft.stone`.

## Decision

- `fallow:commands/scoreboard` keeps the criterion and the display name of each objective that it adds, in data of the world that `kept_world` names. It keeps no score.
- It counts from events: statistic changes and deaths. Each tick it reads health, and the statistics that raise no event.
- It knows `dummy`, `trigger`, `deathCount`, `health` and the statistics. It refuses the other criteria of vanilla.

## Consequences

- A criterion counts on after a restart, when that world is an Anvil world that is not read-only.
- An objective of a vanilla world does not count until it is removed and added again.
- Turning the plugin off stops the counting and keeps the scores.
