<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-world-gen

by orewyn

The part `fallow-world-gen`, with the plugin `fallow:world-gen`: Terrain, caves, biomes, ores, trees, structures.

It holds the vanilla world generator. It is `no_std` on the orewyn SDK. A plugin of yours links the generator alone with the feature `library`, which leaves `fallow:world-gen` out.

## Run it

Each generation thread takes its share of the work ([numbers](../../docs/design/plugins.md#the-generator)).

## Use it from another plugin

`contract::Generators` is the whole generator behind `orewyn:world-gen/api`; hand the four functions of the contract on to it, and `generate_tile` of `orewyn:world-gen/tiles`, as [the plugin](src/plugin.rs) does. Its parts are public too: `terrain::TerrainGenerator`, `provider::VanillaGenerator` and `features::FeatureWorld`. The plugin needs the permission `host:vanilla-data/read`. [`examples/mushroom-world`](../../examples/mushroom-world) is such a plugin: it changes the preset of the world before it hands the call on.

A chunk takes three steps: `carvers`, `features`, which also writes into the chunks around, and `full`. The instance asks for the `features` step in tiles of up to 2 by 2 chunks, and one call decorates a tile. What an unfinished chunk carries from one step to the next is saved with it. [`Served`](src/provider/serve.rs) takes chunks through the steps in memory, as the instance does.

## Vanilla recordings

The tests compare the generator, block for block, with the chunks in [`tests/recordings/`](tests/recordings/) of all three dimensions and of the presets `large_biomes`, `amplified` and `single_biome_surface`, which record what a Minecraft 26.4.1 world holds when its chunks are decorated in the order in which an instance decorates chunks asked for together: tiles of 2 by 2 in four turns, and x then z in a tile. After a change to that order, or to record other chunks, run [`reference/record-chunks.sh`](reference/record-chunks.sh).

Without `data/vanilla` the tests fail: `cargo xtask check` extracts it first.
