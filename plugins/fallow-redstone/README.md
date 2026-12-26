<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-redstone

by orewyn

The part `fallow-redstone`: redstone dust, torches, repeaters, comparators, levers, buttons, pressure plates, observers, lamps, copper bulbs, doors, trapdoors, fence gates and the rails that signals power. The engine is orewyn's, copied as it is. With the feature `library` it exports no plugin, so any plugin can link `Rules`.

## Run the plugin

The plugin claims the hooks of these blocks, so orewyn's rules do not run for them. It reads the vanilla data when it starts, so it needs raised limits.

```toml
[plugins."fallow:redstone"]
worlds = ["orewyn:*"]
raise-limits = true
```

## What orewyn still does

The SDK cannot express these yet, so the plugin does not claim them:

- pistons: no moving blocks;
- note blocks and bells: no sound that every player near a block hears;
- TNT: no priming;
- hoppers, droppers, dispensers and crafters: no items in containers;
- detector rails and minecarts: no minecarts;
- tripwire, targets, lightning rods, daylight detectors, lecterns, shelves, jukeboxes, big dripleaf and redstone ore.

Opening a door, trapdoor or gate by hand stays with orewyn too.

## Differences

- Circuits of claimed blocks react in rounds of the same tick, so the order of updates can differ from vanilla's.
- Comparators read no containers or item frames, and copper bulbs make no sound.
- The SDK counts no entities: a plate or a wooden button stays pressed while something touches it, a weighted plate gives 1, and arrows count as any entity.
- The height of every world is that of the overworld.
- What the plugin remembers, such as the output of a comparator, is one for all worlds and is lost on a reload.
- The recorded vanilla cases of orewyn do not run against the plugin: the test harness of the SDK cannot run them.
