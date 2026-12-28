<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-world-gen

by orewyn

The part `fallow-world-gen`, with the plugin `fallow:world-gen`: Terrain, caves, biomes, ores, trees, structures.

It holds the vanilla world generator. Where vanilla goes by a block tag, such as `#minecraft:replaceable_by_trees`, generation follows the tags of the data packs, as they are when the plugin first makes a chunk. It is `no_std` on the orewyn SDK. A plugin of yours links the generator alone with the feature `library`, which leaves `fallow:world-gen` out.

## Run it

Each generation thread takes its share of the work ([numbers](../../docs/design/plugins.md#the-generator)).

## Use it from another plugin

`contract::Generators` is the whole generator behind `orewyn:world-gen/api`; hand the four functions of the contract on to it, and `generate_tile` of `orewyn:world-gen/tiles`, as [the plugin](src/plugin.rs) does. Its parts are public too: `terrain::TerrainGenerator`, `provider::VanillaGenerator` and `features::FeatureWorld`. Give `Generators::follow_tags` the tags of the instance (`Ctx::block_tag`) before the other calls, or the generator goes by vanilla's own tags. The plugin needs the permissions `host:vanilla-data/read` and `host:registry/read`. [`examples/mushroom-world`](../../examples/mushroom-world) is such a plugin: it changes the preset of the world before it hands the call on.

[`examples/grove`](../../examples/grove) grows a tree and buries ore from another plugin. It places the features of this library with `place` of [`fallow-commands`](../fallow-commands).

A chunk takes three steps: `carvers`, `features`, which also writes into the chunks around, and `full`. The instance asks for the `features` step in tiles of up to 2 by 2 chunks, and one call decorates a tile. What an unfinished chunk carries from one step to the next is saved with it. [`Served`](src/provider/serve.rs) takes chunks through the steps in memory, as the instance does.

## Vanilla recordings

The tests compare the generator, block for block, with the chunks in [`tests/recordings/`](tests/recordings/) of all three dimensions and of the presets `large_biomes`, `amplified` and `single_biome_surface`, which record what a Minecraft 26.4.1 world holds when its chunks are decorated in the order in which an instance decorates chunks asked for together: tiles of 2 by 2 in four turns, and x then z in a tile. After a change to that order, or to record other chunks, run [`reference/record-chunks.sh`](reference/record-chunks.sh).

Without `data/vanilla` the tests fail: `cargo xtask check` extracts it first.

## Compare every structure

The committed recordings hold only a few chunks. To compare 6 by 6 chunks around the nearest one of every structure of a seed, record them into a folder outside the repository, then run the test that reads it:

```sh
plugins/fallow-world-gen/reference/record-chunks.sh structures 4242 /tmp/structures
FALLOW_RECORDINGS=/tmp/structures cargo nextest run -p fallow-world-gen --features library --lib \
    --run-ignored only recorded_structures
```

The test names each file whose blocks differ. It compares blocks, not block entities or entities, and passes over what vanilla's fluid ticks do after generation: water and lava that flowed, obsidian where lava was, and bubble columns.
