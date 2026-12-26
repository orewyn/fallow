<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-copper

by orewyn

The part `fallow-copper`: copper that ages as in vanilla, faster among older copper and not at all next to younger. With the feature `library` it exports no plugin, so any plugin can link it: give `Copper::random_tick` the random ticks of the blocks that your manifest claims.

## Run the plugin

The plugin `fallow:copper` claims the random ticks of every copper block that still ages, so orewyn's own rule does not run for them and nothing has to be turned off. An extension without a `worlds` list runs in the default world only, and orewyn keeps ageing the copper of the other worlds.

```toml
[plugins."fallow:copper"]
worlds = ["orewyn:*"]
```

With `"vanilla:copper" = false` copper ages only where the plugin runs.

## What orewyn still does

Waxing, scraping and lightning cleaning copper wait until a plugin can claim the use of a block. The chances are vanilla's; the random numbers are not.
