<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-mobs

by orewyn

The part `fallow-mobs`: what vanilla's animals, fish and squid want. They stroll, look around, follow food and their parents, breed, panic, sit and follow their owner. Sheep graze, chickens lay, armadillos roll up and rabbits hop.

The plugin chooses what each mob does. orewyn keeps the body: health, drops, saving, paths, breeding and taming.

## Run the plugin

The plugin provides `orewyn:mobs/api`. A world names it in place of `vanilla:mobs`, and it takes the permissions `host:mobs/ground` and `host:instance/read`.

```toml
[worlds."orewyn:world"]
physics = "vanilla:physics"
mobs = "fallow:mobs"
```

A world that uses it cannot turn it off while it runs.

## Turn one mob off

Each mob has a plugin ID of its own. The change applies at the next start. A mob that is off stands still.

```toml
[plugins]
"fallow:mobs/wolf" = false
```

The mobs are `armadillo`, `chicken`, `cod`, `cow`, `glow_squid`, `goat`, `mooshroom`, `pig`, `pufferfish`, `rabbit`, `salmon`, `sheep`, `squid`, `tropical_fish` and `wolf`.

## Use the behaviours in your plugin

With the feature `library` the package exports no plugin. An `Animal` is numbers and food, so you can change them. This pig follows gold:

```rust,ignore
const GOLD_PIG: Kind = Kind::Walks(Animal {
    food: &["minecraft:gold_ingot"],
    feeds: &["minecraft:gold_ingot"],
    ..PIG
});
```

`Kind::mob_type` answers `types` and `Kind::mind` gives each mob its mind. [`examples/herd`](../../examples/herd/src/lib.rs) is the whole plugin.

## What is missing

- Monsters, bees and villagers stand still in a world that names `fallow:mobs`. Keep `vanilla:mobs` if you need them ([#10](https://github.com/orewyn/fallow/issues/10), [#11](https://github.com/orewyn/fallow/issues/11)).
- The spawn lists are still orewyn's ([#188](https://github.com/orewyn/fallow/issues/188)).
- The rules of breeding, taming, shearing, grazing and laying are still orewyn's ([#189](https://github.com/orewyn/fallow/issues/189)).
