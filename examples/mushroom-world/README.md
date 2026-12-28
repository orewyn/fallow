# fallow-example-mushroom-world

A world generator that makes every overworld one great mushroom field. The terrain, caves, ores and structures are vanilla's, from the library of [`fallow-world-gen`](../../plugins/fallow-world-gen). The Nether and the End are vanilla's too.

```toml
[[world]]
name = "overworld"
generator = "example:mushroom-world"

[plugins]
raise-limits = true
```

The plugin changes what it is told about the world, then hands the call on to `contract::Generators`. A plugin of your own can change the seed or the preset in the same way.
