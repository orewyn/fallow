<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-fire

by orewyn

The part `fallow-fire`: fire that ages, spreads and burns blocks away, and lava that sets things alight. The rules are orewyn's, ported from vanilla. With the feature `library` it exports no plugin, so any plugin can link `Fire`.

## Run the plugin

The plugin claims the scheduled tick of fire and the random tick of lava, so orewyn's rules do not run for them. It reads the vanilla data on its first call, so it needs raised limits.

```toml
[plugins."fallow:fire"]
worlds = ["orewyn:*"]
raise-limits = true
```

## What orewyn still does

Where fire can stay, soul fire, and lighting with flint and steel, fire charges, lightning and explosions.

## Differences

- Fire raises no block events, so no plugin can cancel it.
- TNT that burns is not primed.
- Every world burns as on normal difficulty.
- The blocks that burn for ever are those of the overworld, also in the End.
- Data packs that add biomes shift the climate and humidity that are read.
