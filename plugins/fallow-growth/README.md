<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-growth

by orewyn

The part `fallow-growth`: crops, stems, sugar cane, cactus, bamboo, kelp and vines, saplings and trees, grass, nylium and mushrooms, leaf decay, ice and snow melting, budding amethyst, turtle and sniffer eggs, and bone meal. The rules are those of vanilla. With the feature `library` it exports no plugin, so any plugin can link `Growth`. Where vanilla goes by a block or fluid tag, such as what a crop can stand on or what keeps farmland wet, the rules follow the tags of the world's data packs.

## Run the plugin

The plugin claims hooks of the blocks, so orewyn's rules do not run for those. It reads the vanilla data on its first call, so it needs raised limits.

```toml
[plugins."fallow:growth"]
raise-limits = true
```

## What orewyn still does

- Bone meal on the blocks that also do something else when clicked, such as sweet berry bushes and cave vines, and on those without a `use` claim; bone meal from a dispenser or a plugin.
- The ticks that a change next to a block schedules, and the breaking of blocks that lose their support.
- Copper, which [`fallow-copper`](../fallow-copper) replaces.

## Held to vanilla

`tests/vanilla/` holds cases of bone meal, grass and leaf decay with [recordings of the vanilla server](../../docs/guides/recordings.md). The tests play them on an instance with the plugin.

## Differences

- Growth raises no block events, so no plugin can cancel it.
- Vines and crops see day and night without dusk and dawn.
- Bone meal on grass places no flowers of the biome.
- A grass block is covered by any full block but glass.
- Bone meal is taken in creative too.
