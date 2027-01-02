<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-sculk

by Orewyn

The part `fallow-sculk`: a sculk sensor wakes to steps, landings, placed and broken blocks, opened chests and projectiles up to 8 blocks away. The vibration travels one block each tick. The sensor is then active for 30 ticks, with a signal that is stronger the nearer the vibration was made, and cools down for 10. Whoever sneaks makes no steps, landings or shots, and wool keeps things quiet. Who stands on a sensor wakes it also while sneaking.

With the feature `library` it exports no plugin, so any plugin can link `Sensors`.

## Run the plugin

Orewyn has no sensor of its own, so no `[plugins]` key is needed.

## Differences

- The sensor wakes one tick after the vibration arrives.
- The signal is the `power` of the block. Redstone circuits and comparators do not read it yet ([#298](https://github.com/orewyn/fallow/issues/298)).
- Who stands on a sensor wakes it with the full signal of 15.
- Calibrated sculk sensors and shriekers are not built, and amethyst does not repeat a vibration.
- At most 4,096 sensors listen at once.
