# fallow-world-gen

The library of the part `fallow-world-gen`: Terrain, caves, biomes, ores, trees, structures.

It holds the vanilla world generator, moved from orewyn. It is `no_std` on the orewyn SDK and exports no plugin, so any plugin can link it. The plugin `fallow:world-gen` is in [`plugins/fallow-world-gen`](../../plugins/fallow-world-gen).

## Use it from another plugin

`contract::Generators` is the whole generator behind `orewyn:world-gen/api`; hand the four functions of the contract on to it, as [the plugin](../../plugins/fallow-world-gen/src/plugin.rs) does. Its parts are public too: `terrain::TerrainGenerator`, `provider::VanillaGenerator` and `features::FeatureWorld`. The plugin needs the permission `host:vanilla-data/read`.
