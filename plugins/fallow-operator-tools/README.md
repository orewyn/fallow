<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-copper

# fallow-operator-tools

by Orewyn

The part `fallow-operator-tools`: what an operator in creative changes by hand. With the feature `library` it exports no plugin, so any plugin can link it: give `OperatorTools` the digs and the clicks on blocks, and run its `tick` in each tick.

## Run the plugin

The plugin `fallow:operator-tools` cancels the clicks that it takes, so Orewyn does neither and nothing has to be turned off. It runs in every world.

- **Debug stick.** A left click selects a property of the clicked block. A right click changes its value. Sneak to go backwards. The stick remembers the property for each block. No neighbour is updated and no block breaks.
- **Light block.** A click raises the level by one, and 15 turns to 0.

## What differs from vanilla

A block with a use of its own, such as a lever or a chest, is not used by a right click with the debug stick: the click changes the block instead. A plugin cannot yet act after the block's own use ([Orewyn#3405](https://github.com/orewyn/orewyn/issues/3405)).
