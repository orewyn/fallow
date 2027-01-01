<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-block-uses

by Orewyn

The part `fallow-block-uses`: what clicks on blocks do as in vanilla. So far cauldrons, flower pots, cakes, pumpkins, composters and the dragon egg. With the feature `library` it exports no plugin, so any plugin can link it: give `BlockUses` the clicks on the blocks that you claim and the digs, and run its `tick` in each tick. For a composter, give `feed_composter` what a hopper puts in, `composter_placed` each one that is set and `ripen_composter` its scheduled ticks. `compost_chance` is the chance of an item. `use_cauldron` is one click on a cauldron, `use_pot` one click on a flower pot, `use_cake` is one click on a cake or candle cake, `carve` carves a pumpkin, and `jump` moves a block as a dragon egg moves. [`examples/restless-gold`](../../examples/restless-gold) is a plugin of another author made from the library.

## Run the plugin

The plugin `fallow:block-uses` claims the clicks on cauldrons, flower pots, cakes, candle cakes, pumpkins, composters and the dragon egg, so Orewyn's own rule does not run for them and nothing has to be turned off. It runs in every world.

- **Cauldron.** Buckets, bottles and water bottles fill and empty it, and water takes the dye off armour, the top pattern off a banner and the colour off a shulker box. Lava and powder snow do not go in under water.
- **Flower pot.** A plant goes into an empty pot, and `pot_flower` is counted. A click with an empty hand, or with anything that is no plant, takes the plant out.
- **Cake.** A hungry or creative player eats a slice, which feeds and is counted in `eat_cake_slice`. A candle goes on a whole cake. Eating a candle cake drops the candle.
- **Pumpkin.** Shears carve its face towards the clicked side, or back at the player from the top or bottom. Four seeds drop, and the shears wear.
- **Composter.** A compostable item goes in by hand or hopper with vanilla's chance, and the first layer always stays. A full one ripens after 20 ticks and a click or a hopper takes the bone meal. The chances are a table of the part, so a data pack does not change them.
- **Dragon egg.** A click, or a punch outside creative mode, moves it to a free place nearby with a trail.

## What Orewyn still does

A hopper takes the bone meal of a ready composter by Orewyn's rule, and a comparator reads its level. Rain, snow and dripstone fill cauldrons without the plugin. Orewyn lights and pinches the candle of a cake: the plugin leaves those clicks to it. Orewyn places decorated pots and keeps what they hold, and lets the dragon egg fall. A punch at the egg is taken from the dig before Orewyn checks spawn protection and the world border, so an egg can be punched away inside them; a click respects both.
