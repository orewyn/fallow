<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-fire

by orewyn

The part `fallow-fire`: fire that ages, spreads and burns blocks away, and lava that sets things alight. The rules are those of vanilla. With the feature `library` it exports no plugin, so any plugin can link `Fire`. Where vanilla goes by a block tag, such as `#minecraft:infiniburn_overworld`, the rules follow the tags of the world's data packs.

## Run the plugin

The plugin claims the scheduled tick of fire and the random tick of lava, so orewyn's rules do not run for them. It reads the vanilla data on its first call, so it needs raised limits.

```toml
[plugins."fallow:fire"]
raise-limits = true
```

## What orewyn still does

Where fire can stay, soul fire, and lighting with flint and steel, fire charges, lightning and explosions.

## Differences

- Fire raises no block events, so no plugin can cancel it.
- TNT that burns is not primed.
