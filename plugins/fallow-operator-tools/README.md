<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-copper

# fallow-operator-tools

by Orewyn

The part `fallow-operator-tools`: what an operator in creative changes by hand. With the feature `library` it exports no plugin, so any plugin can link it: give `OperatorTools` the digs and the clicks on blocks, and run its `tick` in each tick.

## Run the plugin

The plugin `fallow:operator-tools` takes the clicks that are its own, so Orewyn does neither and nothing has to be turned off. It runs in every world.

- **Debug stick.** A left click selects a property of the clicked block. A right click changes its value. Sneak to go backwards. As in vanilla, a lever, door or chest is used first: to change one, sneak. The stick remembers the property for each block. No neighbour is updated and no block breaks.
- **Light block.** A click raises the level by one, and 15 turns to 0.

## Who may use them

A player in creative with the permission. Without a permission plugin, operators of level 2 have each, as in vanilla:

| Permission | Allows |
|---|---|
| `fallow:operator-tools.debug-stick` | The debug stick |
| `fallow:operator-tools.light-block` | A click on a light block |

A plugin that links the library declares the same two names in its manifest.
