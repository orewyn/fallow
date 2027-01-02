<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-redstone

by Orewyn

The part `fallow-redstone`: redstone dust, torches, repeaters, comparators, levers, buttons, pressure plates, observers, lamps, copper bulbs, doors, trapdoors, fence gates, the rails that signals power, tripwire, targets, lightning rods, daylight detectors, lecterns, shelves, jukeboxes, big dripleaf and redstone ore. With the feature `library` it exports no plugin, so any plugin can link `Rules`.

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
- lecterns: the plugin ends the pulse of a turned page, but no hook tells it that a page turned;
- lightning rods: Orewyn powers a struck rod, and the plugin lets it go.

Opening a door, trapdoor or gate by hand stays with Orewyn too.

## Recorded circuits

`tests/vanilla` holds circuit cases and what vanilla did on every tick. The test `tests/it/recorded` plays each on an instance with the plugin alone, sets every block in one step, and compares every watch. Vanilla's recorder placed the blocks as a player does, so the case with a comparator that has an input at once gets it from the hand of the player. A case that the plugin cannot match is in a list there, and leaves it when it passes.

## Differences

- The updates of a change run before it returns, as in vanilla, up to 64 changes inside one another. Deeper ones wait until the running hook returns.
- Comparators read the signal that a block state gives, such as the level of a composter. Of the containers they read only the command blocks, which give their success count. They read no inventories, do not read item frames yet, and copper bulbs make no sound.
- A block takes its state from its surroundings when a player places it, not when a command or a plugin sets it. Redstone dust connects either way.
- The height of every world is that of the overworld.
- A daylight detector sees rain and thunder at once, not as they fade in.
- A hit on redstone ore asks the protection of the world, not the other plugins that watch the dig.
- What the plugin remembers, such as the output of a comparator, is lost on a reload.
