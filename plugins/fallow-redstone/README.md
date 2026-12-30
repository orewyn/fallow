<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-redstone

by Orewyn

The part `fallow-redstone`: redstone dust, torches, repeaters, comparators, levers, buttons, pressure plates, observers, lamps, copper bulbs, doors, trapdoors, fence gates and the rails that signals power. With the feature `library` it exports no plugin, so any plugin can link `Rules`.

## Run the plugin

The plugin claims the hooks of these blocks, so Orewyn's rules do not run for them. It reads the vanilla data when it starts, so it needs raised limits.

```toml
[plugins."fallow:redstone"]
raise-limits = true
```

## What Orewyn still does

The plugin does not claim these yet:

- pistons: no moving blocks;
- note blocks and bells: no sound that every player near a block hears;
- TNT: no priming;
- hoppers, droppers, dispensers and crafters: no items in containers;
- detector rails and minecarts: a cart raises no touch of a rail, and the plugin moves none;
- tripwire, targets, lightning rods, daylight detectors, lecterns, shelves, jukeboxes, big dripleaf and redstone ore.

Opening a door, trapdoor or gate by hand stays with Orewyn too.

## Recorded circuits

`tests/vanilla` holds circuit cases and what vanilla did on every tick. The test `tests/it/recorded` plays each on an instance with the plugin alone, sets one block at a time, and compares every watch. A case that the plugin cannot match is in a list there, and leaves it when it passes.

## Differences

- Circuits of claimed blocks react in rounds of the same tick, so the order of updates can differ from vanilla's.
- Comparators read no containers, do not read item frames yet, and copper bulbs make no sound.
- The SDK counts no entities: a plate or a wooden button stays pressed while something touches it, a weighted plate gives 1 (orewyn#3447), and arrows count as any entity.
- A block takes its state from its surroundings when a player places it, not when a command or a plugin sets it. Redstone dust connects either way.
- Blocks that are set in the same tick all stand before the hook of the first one runs, so a circuit set at once can start unlike vanilla's (orewyn#3446).
- The height of every world is that of the overworld.
- What the plugin remembers, such as the output of a comparator, is lost on a reload.
- Some recorded circuits differ from vanilla today. The test lists each one with its reason.
