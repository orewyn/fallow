<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-daylight

by Orewyn

The part `fallow-daylight`: the day passes, rain and thunder come and go while the game rules `advance_time` and `advance_weather` hold, at the pace of the world's clock, so a clock that is paused or has another rate holds, and players rest in beds and at respawn anchors. The weather timers are those of Orewyn. With the feature `library` it exports no plugin, so any plugin can link `Daylight`; the crate docs show how, and [`examples/daylight`](../../examples/daylight) does it for one world.

## Run the plugin

The plugin runs the day with the weather, and beds with the night, with no config. Switch either off apart in its `config.toml` (`plugins/fallow.daylight/config.toml`), for example to run a day of your own:

```toml
run = false
sleep = false
```

Orewyn runs no day and puts no player to bed of its own, so a part that is off leaves the time standing or beds that do nothing.

Unless `sleep` is off, the plugin claims the use of every bed and of the respawn anchor, and what a dispenser gives out at an anchor: it sets respawn points, charges anchors, also with the glowstone of a dispenser, blows up beds and anchors in the wrong dimension, lays players down at night unless a monster is near the bed (8 blocks across and 5 up or down; never for a player in creative mode), counts them as `players_sleeping_percentage` says, and skips to the morning.

## What Orewyn still does

The respawn itself and the charge it takes, getting up when a sleeper asks, is hurt, moves or loses its bed, the phantom timer, lightning, snow and ice, saving the time, weather and respawn points, and showing them to players.

## Differences

- A zombified piglin never keeps a player awake: the SDK does not say whether it is angry.
- A bed is in reach as far as a player can click.
- Only players who entered a world since the plugin started hear an anchor.
- Each tick raises `orewyn:world/settings-changed`.
