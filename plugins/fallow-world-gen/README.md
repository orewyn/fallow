<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-world-gen

by Orewyn

The part `fallow-world-gen`, with the plugin `fallow:world-gen`: Terrain, caves, biomes, ores, trees, structures.

It holds the vanilla world generator. Where vanilla goes by a block, fluid or biome tag, such as `#minecraft:replaceable_by_trees`, `#minecraft:supports_lily_pad` or `#minecraft:has_structure/village_taiga`, generation follows the tags of the data packs, as they are when the plugin first makes a chunk. It is `no_std` on the Orewyn SDK. A plugin of yours links the generator alone with the feature `library`, which leaves `fallow:world-gen` out.

## Run it

Leave `tick.generation-threads` at its default, `0`, which is one thread for each core. Each thread takes its share of the work, and adds to the memory that the instance uses. Set fewer threads when the instance shares the machine, has a CPU quota or is short of memory ([numbers](../../docs/design/plugins.md#the-generator)).

## Use it from another plugin

`contract::Generators` is the whole generator behind `orewyn:world-gen/api`; hand the four functions of the contract on to it, and `generate_tile` of `orewyn:world-gen/tiles`, as [the plugin](src/plugin.rs) does. Its parts are public too: `terrain::TerrainGenerator`, `provider::VanillaGenerator` and `features::FeatureWorld`. Give `Generators::follow_tags` the tags of the instance (`Ctx::registry_tag`) before the other calls, or the generator goes by vanilla's own tags. The plugin needs the permissions `host:vanilla-data/read` and `host:registry/read`. [`examples/mushroom-world`](../../examples/mushroom-world) is such a plugin: it changes the preset of the world before it hands the call on.

[`examples/grove`](../../examples/grove) grows a tree and buries ore from another plugin. It places the features of this library with `place` of [`fallow-commands`](../fallow-commands).

A chunk takes three steps: `carvers`, `features`, which also writes into the chunks around, and `full`. The instance asks for the `features` step in tiles of up to 2 by 2 chunks, and one call decorates a tile. What an unfinished chunk carries from one step to the next is saved with it. A full chunk asks the instance to tick the water and lava that vanilla ticks as the chunk becomes full, so they flow as soon as it loads. [`Served`](src/provider/serve.rs) takes chunks through the steps in memory, as the instance does.

## Vanilla recordings

The tests compare the generator, block for block, with the chunks in [`tests/recordings/`](tests/recordings/) of all three dimensions of the presets `large_biomes`, `amplified` and `single_biome_surface`, and of icebergs with a hollow, of a lake above the land and of an ancient city whose sculk veins spread beside sculk, which record what a Minecraft 26.4.1 world holds when its chunks are decorated in the order in which an instance decorates chunks asked for together: tiles of 2 by 2 in four turns, and x then z in a tile. The recorder reads each block from the chunk section, as vanilla saves it. `getBlockState` of vanilla answers air for a section that holds only air blocks, also where the section holds cave air. After a change to that order, or to record other chunks, run [`reference/record-chunks.sh`](reference/record-chunks.sh).

Without `data/vanilla` the tests fail: `cargo xtask check` extracts it first.

## Compare every structure

The committed recordings hold only a few chunks. To compare 6 by 6 chunks around the nearest one of every structure of a seed, record them into a folder outside the repository, then run the test that reads it:

```sh
plugins/fallow-world-gen/reference/record-chunks.sh structures 4242 /tmp/structures
FALLOW_RECORDINGS=/tmp/structures cargo nextest run -p fallow-world-gen --features library --lib \
    --run-ignored only recorded_structures
```

The test names each file whose blocks differ. It compares blocks, not block entities or entities, and passes over what vanilla's fluid ticks do after generation: water and lava that flowed, obsidian where lava was, bubble columns, blocks that water from two sides filled, and plants that it washed away there.

## Compare an area

A server decorates in the order in which its chunks are asked for and its threads finish them, and some features depend on that order. To tell such a difference from a bug, record the area with vanilla decorating in the order of an instance, then run the same test. `area` takes a dimension (`overworld`, `nether` or `end`), a seed, the first chunk in x and in z, the side in chunks and a folder:

```sh
plugins/fallow-world-gen/reference/record-chunks.sh area nether 5 0 0 32 /tmp/area
FALLOW_RECORDINGS=/tmp/area cargo nextest run -p fallow-world-gen --features library --lib \
    --run-ignored only recorded_structures
```
