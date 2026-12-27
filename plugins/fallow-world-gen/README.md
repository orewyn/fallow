<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-world-gen

by orewyn

The part `fallow-world-gen`, with the plugin `fallow:world-gen`: Terrain, caves, biomes, ores, trees, structures.

It holds the vanilla world generator. It is `no_std` on the orewyn SDK. A plugin of yours links the generator alone with the feature `library`, which leaves `fallow:world-gen` out.

## Run it

Until the copies of the generator share their work ([#103](https://github.com/orewyn/fallow/issues/103)), set `tick.generation-threads = 1` for a world of `fallow:world-gen`: four threads take four times the CPU and 2.7 times the memory of one, and are slower ([numbers](../../docs/design/plugins.md#the-generator)). The setting also limits the threads that light chunks.

## Use it from another plugin

`contract::Generators` is the whole generator behind `orewyn:world-gen/api`; hand the four functions of the contract on to it, as [the plugin](src/plugin.rs) does. Its parts are public too: `terrain::TerrainGenerator`, `provider::VanillaGenerator` and `features::FeatureWorld`. The plugin needs the permission `host:vanilla-data/read`.

A chunk takes three steps: `carvers`, `features`, which also writes into the chunks around, and `full`. What an unfinished chunk carries from one step to the next is saved with it. [`Served`](src/provider/serve.rs) takes chunks through the steps in memory, as the instance does.

## Vanilla recordings

The tests compare the generator, block for block, with the chunks in [`tests/recordings/`](tests/recordings/), which record what a Minecraft 26.4.1 world holds when its chunks are decorated in x then z order, as an instance does for chunks asked for together. After a change to that order, or to record other chunks, run [`reference/record-chunks.sh`](reference/record-chunks.sh).

Without `data/vanilla` the tests fail: `cargo xtask check` extracts it first.
