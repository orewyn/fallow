<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-world-gen

by orewyn

The part `fallow-world-gen`, with the plugin `fallow:world-gen`: Terrain, caves, biomes, ores, trees, structures.

It holds the vanilla world generator, moved from orewyn. It is `no_std` on the orewyn SDK. A plugin of yours links the generator alone with the feature `library`, which leaves `fallow:world-gen` out.

## Run it

Until the copies of the generator share their work ([#103](https://github.com/orewyn/fallow/issues/103)), set `tick.generation-threads = 1` for a world of `fallow:world-gen`: four threads take four times the CPU and 2.7 times the memory of one, and are slower ([numbers](../../docs/design/plugins.md#the-generator)). The setting also limits the threads that light chunks.

## Use it from another plugin

`contract::Generators` is the whole generator behind `orewyn:world-gen/api`; hand the four functions of the contract on to it, as [the plugin](src/plugin.rs) does. Its parts are public too: `terrain::TerrainGenerator`, `provider::VanillaGenerator` and `features::FeatureWorld`. The plugin needs the permission `host:vanilla-data/read`.

The copies of the plugin, one for each generation thread, share what they compute. `Generators::sharing` takes a `cache::Cache` for that; [the plugin](src/plugin.rs) implements it with `orewyn::cache`, which needs `host:cache/use`. Without it each copy computes its own.

## Vanilla recordings

The tests compare the generator with what Minecraft 26.4.1 wrote, in [`reference/vanilla/`](reference/vanilla/). `chunks_*.txt` hold every block of some overworld, nether and end chunks, taken from a vanilla server that decorated its chunks in the order of [`order.rs`](src/provider/order.rs). After a change to that order, or to record other chunks, run [`reference/record-chunks.sh`](reference/record-chunks.sh).

Without `data/vanilla` the tests fail: `cargo xtask check` extracts it first.
