<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-block-uses

by Orewyn

The part `fallow-block-uses`: what clicks on blocks do as in vanilla. So far flower pots and the dragon egg. With the feature `library` it exports no plugin, so any plugin can link it: give `BlockUses` the clicks on the blocks that you claim and the digs, and run its `tick` in each tick. `use_pot` is one click on a flower pot, and `jump` moves a block as a dragon egg moves. [`examples/restless-gold`](../../examples/restless-gold) is a plugin of another author made from the library.

## Run the plugin

The plugin `fallow:block-uses` claims the clicks on flower pots and on the dragon egg, so Orewyn's own rule does not run for them and nothing has to be turned off. It runs in every world.

- **Flower pot.** A plant goes into an empty pot, and `pot_flower` is counted. A click with an empty hand, or with anything that is no plant, takes the plant out.
- **Dragon egg.** A click, or a punch outside creative mode, moves it to a free place nearby with a trail.

## What Orewyn still does

Orewyn places decorated pots and keeps what they hold, and lets the dragon egg fall. A punch at the egg is taken from the dig before Orewyn checks spawn protection and the world border, so an egg can be punched away inside them; a click respects both.
