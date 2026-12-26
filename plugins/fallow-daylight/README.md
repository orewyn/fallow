<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-daylight

by orewyn

The part `fallow-daylight`: the day passes, rain and thunder come and go while the game rules `advance_time` and `advance_weather` hold, and players rest in beds and at respawn anchors. The weather timers are orewyn's, ported from vanilla. With the feature `library` it exports no plugin, so any plugin can link `Daylight`; the crate docs show how.

## Run the plugin

The plugin does nothing until its `config.toml` (`plugins/fallow.daylight/config.toml`) says so. The day with the weather, and beds with the night, are switched on apart:

```toml
run = true
sleep = true
```

With each, turn off orewyn's own, else both run:

```toml
[plugins]
"vanilla:daylight" = false
"vanilla:sleep" = false
```

With `sleep`, the plugin claims the use of every bed and of the respawn anchor: it sets respawn points, charges anchors, blows up beds and anchors in the wrong dimension, lays players down at night, counts them as `players_sleeping_percentage` says, and skips to the morning.

## What orewyn still does

The respawn itself and the charge it takes, getting up when a sleeper asks, is hurt, moves or loses its bed, the phantom timer, lightning, snow and ice, saving the time, weather and respawn points, and showing them to players.

## Differences

- Monsters near a bed do not keep a player awake: the SDK shows a plugin only its own mobs.
- A bed is in reach as far as a player can click, and a respawn point looks south.
- Beds and anchors say their lines in English above the hotbar, and anchors make no sound.
- `/time rate` and `/time pause` do not reach the plugin's day.
- A restart or `/weather` draws a new length for the weather.
- The Nether and the End of the day cycle are known by their names, and share the overworld's day.
- Each tick raises `orewyn:world/settings-changed`.
