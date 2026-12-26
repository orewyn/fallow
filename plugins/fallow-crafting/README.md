<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-crafting

by orewyn

The part `fallow-crafting`: the plugin `fallow:crafting` and vanilla's brewing. With the feature `library` it exports no plugin, so any plugin can link it.

## The plugin

`fallow:crafting` claims the brewing stand and brews vanilla's recipes, which it reads from the extracted data at its start. orewyn keeps the screen, the slots, the fuel and the hoppers.

It does not run furnaces, campfires, enchanting tables, anvils, smithing tables, beacons or conduits yet: orewyn still does.

## Use the library

`Brewing` holds recipes and makes no host call. Add each file of vanilla's `data/minecraft/recipe/brewing`, then ask it in your `#[orewyn::brew]` handler:

```rust
let mut brewing = fallow_crafting::Brewing::default();
brewing.add(&file)?;
let bottles = brewing.brew(ingredient, bottles);
```

[`plugin.rs`](src/plugin.rs) is the whole handler.
