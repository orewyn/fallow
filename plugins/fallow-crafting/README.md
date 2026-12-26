<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-crafting

by orewyn

The part `fallow-crafting`: the plugin `fallow:crafting` and vanilla's brewing, smelting and enchanting table. With the feature `library` it exports no plugin, so any plugin can link it.

## The plugin

`fallow:crafting` claims the brewing stand, the furnace, the blast furnace, the smoker and the enchanting table. It runs vanilla's recipes and enchantments, which it reads from the extracted data. orewyn keeps the screen, the slots, the fuel, the hoppers and what a press of a button takes.

A claimed furnace cooks only what the plugin knows, so recipes that other plugins add with `host:recipes` do not cook in one.

An enchanting table offers the same costs and enchantments as orewyn's for the same item, player seed and bookshelves, but for these differences:

- A button names the enchantment that is first by ID, not one that the seed picks, and names none on a book. orewyn reads the name from the item that the plugin answers.
- An enchanted book keeps the book's name, lore, custom data and repair cost, and drops its other components.
- A button that has a cost but no enchantment to give is empty.

It does not run campfires, anvils, smithing tables, beacons or conduits yet: orewyn still does.

## Use the library

`Brewing` and `Smelting` hold recipes, `Enchanting` holds enchantments, and none of them makes a host call. Add each file of vanilla's `data/minecraft/recipe/brewing`, then ask it in your `#[orewyn::brew]` handler:

```rust
let mut brewing = fallow_crafting::Brewing::default();
brewing.add(&file)?;
let bottles = brewing.brew(ingredient, bottles);
```

`Enchanting::offers` answers a `#[orewyn::enchant_offers]` handler with the seed as an `i32`, and `Enchanting::bookshelves` counts the shelves around the table.

[`plugin.rs`](src/plugin.rs) has the whole handlers.
