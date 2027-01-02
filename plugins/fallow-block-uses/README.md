<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-block-uses

by Orewyn

The part `fallow-block-uses`: what clicks on blocks do as in vanilla. So far cauldrons, flower pots, cakes, pumpkins, composters, the dragon egg, mud from water bottles, and what axes, hoes and shovels do to blocks. With the feature `library` it exports no plugin, so any plugin can link it: give `BlockUses` the clicks on the blocks that you claim the digs and the `orewyn:player/use-item-on-block` events, and run its `tick` in each tick. For a composter, give `feed_composter` what a hopper puts in, `composter_placed` each one that is set and `ripen_composter` its scheduled ticks. `compost_chance` is the chance of an item. `use_cauldron` is one click on a cauldron, `use_pot` one click on a flower pot, `dispense_mud` what a dispenser does to dirt, `use_cake` is one click on a cake or candle cake, `carve` carves a pumpkin, `jump` moves a block as a dragon egg moves, `tool_change` says what a tool changes in a block and `douse` puts out a campfire with a shovel. [`examples/restless-gold`](../../examples/restless-gold) is a plugin of another author made from the library.

## Run the plugin

The plugin `fallow:block-uses` claims the clicks on cauldrons, flower pots, cakes, candle cakes, pumpkins, campfires, composters, the dragon egg and dirt, and takes the use of a tool on any block, so Orewyn's own rule does not run for them and nothing has to be turned off. It runs in every world.

- **Cauldron.** Buckets, bottles and water bottles fill and empty it, and water takes the dye off armour, the top pattern off a banner and the colour off a shulker box. Lava and powder snow do not go in under water.
- **Flower pot.** A plant goes into an empty pot, and `pot_flower` is counted. A click with an empty hand, or with anything that is no plant, takes the plant out.
- **Cake.** A hungry or creative player eats a slice, which feeds and is counted in `eat_cake_slice`. A candle goes on a whole cake. Eating a candle cake drops the candle.
- **Pumpkin.** Shears carve its face towards the clicked side, or back at the player from the top or bottom. Four seeds drop, and the shears wear.
- **Composter.** A compostable item goes in by hand or hopper with vanilla's chance, and the first layer always stays. A full one ripens after 20 ticks and a click or a hopper takes the bone meal. The chances are a table of the part, so a data pack does not change them.
- **Mud.** A water bottle used on dirt, coarse dirt or rooted dirt, by hand or from a dispenser, makes mud and leaves a glass bottle. There are no splash particles.
- **Dragon egg.** A click, or a punch outside creative mode, moves it to a free place nearby with a trail.

- **Axe.** Strips wood, which keeps its axis. A shield in the other hand holds the axe back, unless the player sneaks.
- **Hoe.** Tills the blocks of `#minecraft:turns_into_farmland` and coarse dirt, and takes the hanging roots out of rooted dirt. A shield holds it back too.
- **Shovel.** Makes a path of the blocks of `#minecraft:turns_into_dirt_path`, and puts out a campfire. A shield holds the path back, but not the campfire.

Tilling and paths need air above and no click from below. A tool wears by one for each change.

Waxing, scraping and unwaxing copper are not part of this plugin: [`fallow:copper`](../fallow-copper) does them.

## What Orewyn still does

A hopper takes the bone meal of a ready composter by Orewyn's rule, and a comparator reads its level. Rain, snow and dripstone fill cauldrons without the plugin. Orewyn lights and pinches the candle of a cake: the plugin leaves those clicks to it. Orewyn places decorated pots and keeps what they hold, and lets the dragon egg fall. A punch at the egg is taken from the dig before Orewyn checks spawn protection and the world border, so an egg can be punched away inside them; a click respects both.
