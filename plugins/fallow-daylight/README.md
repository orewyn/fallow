<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-daylight

by orewyn

The part `fallow-daylight`: the day passes, and rain and thunder come and go, while the game rules `advance_time` and `advance_weather` hold. The weather timers are orewyn's, ported from vanilla. With the feature `library` it exports no plugin, so any plugin can link `Daylight`; the crate docs show how.

## Run the plugin

The plugin does nothing until its `config.toml` (`plugins/fallow.daylight/config.toml`) says so:

```toml
run = true
```

With it, turn off orewyn's own day, else both run:

```toml
[plugins]
"vanilla:daylight" = false
```

Beds and sleeping stay on: orewyn keeps them under `vanilla:sleep`.

## What orewyn still does

Beds, sleeping, the share of sleepers, skipping the night, respawn anchors, exploding beds, the phantom timer, lightning, snow and ice, saving the time and weather, and showing them to players. The plugin does not do any of these yet.

## Differences

- `/time rate` and `/time pause` do not reach the plugin's day.
- A restart or `/weather` draws a new length for the weather.
- The Nether and the End are known by their names, and share the overworld's day.
- Each tick raises `orewyn:world/settings-changed`.
