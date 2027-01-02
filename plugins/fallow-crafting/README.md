<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-crafting

by Orewyn

The part `fallow-crafting`: the plugin `fallow:crafting` and vanilla's brewing, smelting, enchanting table, anvil, smithing table, grindstone, loom, cartography table, beacons and conduits. With the feature `library` it exports no plugin, so any plugin can link it.

## The plugin

`fallow:crafting` turns on vanilla's recipes of the crafting grid (dyeing and repairing included) and of the stonecutter, as Orewyn holds none. They stay vanilla's recipes, which another plugin can remove or replace. It needs `host:recipes/write` for that. Where a recipe names an item tag, or the enchanting table, the anvil or the grindstone a block or enchantment tag, the plugin takes the tag as the data packs of the world merged it.

It also claims the brewing stand, the furnace, the blast furnace, the smoker, the two campfires, the enchanting table, the smithing table, the three anvils, the grindstone, the loom, the cartography table, the beacon and the conduit. It runs vanilla's recipes and enchantments, which it reads from the extracted data. Orewyn keeps the screen, the slots, the fuel, the hoppers, what a press of a button takes, how an anvil wears, the patterns of a loom, the maps that a table scales, copies or locks, and a beacon's pyramid, beam and screen and a conduit's water and frame.

A conduit whose frame has all 42 blocks attacks as in vanilla. Every two seconds it does 4 magic damage to one hostile mob in water or rain, and holds on to it while it lives and is less than 8 blocks away. It names the mob in its block entity, so clients draw the ring. A mob has health only while a plugin runs it, so a drowned or a guardian takes no damage until `fallow:mobs` runs them ([#286](https://github.com/orewyn/fallow/issues/286), [#260](https://github.com/orewyn/fallow/issues/260)).

Furnaces and campfires ask the instance for its recipes first, so those that other plugins add with `host:recipes` cook too and win over vanilla's ([ADR-0026](../../docs/adr/ADR-0026-claimed-furnaces-ask-the-instance-first.md)). [`examples/crafting`](../../examples/crafting) adds one.

A player gets what Orewyn gives in a station that no plugin claims, but for these differences:

- A vanilla cooking recipe that another plugin removes still cooks.
- A smithing table knows vanilla's recipes only, not those that other plugins add. It takes any item in any slot, and what it makes unlocks no recipe advancement.
- An anvil that is too expensive for a survival player shows no result and no cost, where Orewyn shows the cost.
- An enchanting button names the enchantment that is first by ID, not one that the seed picks, and names none on a book. Orewyn reads the name from the item that the plugin answers.
- An enchanted book keeps the book's name, lore, custom data and repair cost, and drops its other components.
- An enchanting button that has a cost but no enchantment to give is empty.
- A grindstone gives between half and all of the lowest cost of the removed enchantments, as vanilla does, where Orewyn always gives half.

[`tests/vanilla`](tests/vanilla) holds the stations to [recordings](../../docs/guides/recordings.md) of the vanilla server: furnaces, blast furnaces, smokers, brewing stands, both campfires, the anvil, the smithing table, what the enchanting table offers, beacons and conduits. No recording covers taking an enchantment, a beacon's screen, the grindstone, the loom or the cartography table.

## Run the plugin

The plugin reads the brewing recipes and the enchantments when it starts. It reads every other recipe file once, the first time a furnace or a smithing table needs one. Both reads need raised limits: with the instance's limits a call can trap.

```toml
[plugins."fallow:crafting"]
raise-limits = true
```

## Use the library

`Brewing`, `Smelting` and `Smithing` hold recipes, `Enchanting` holds enchantments and items for the table, the anvil and the grindstone, and none of them makes a host call. Add each file of vanilla's `data/minecraft/recipe/brewing` to a `Brewing`, then ask it in your `#[orewyn::brew]` handler:

```rust
let mut brewing = fallow_crafting::Brewing::default();
brewing.add(&file)?;
let bottles = brewing.brew(ingredient, bottles);
```

| Handler | Call |
|---|---|
| `#[orewyn::smelt]` | `Furnace::of` the block, then `Smelting::smelted`; `Furnace::cooker` names the recipes of the instance |
| `#[orewyn::smith]` | `Smithing::smith` |
| `#[orewyn::forge]` | `Enchanting::forge` |
| `#[orewyn::grind]` | `Enchanting::grind` with `level.random(at)`, which draws the experience |
| `#[orewyn::weave]` | `weave` |
| `#[orewyn::chart]` | `chart` of the second slot |
| `#[orewyn::beacon]` | `beacon_gifts`; `beacon_powers` and `beacon_reaches` are its halves |
| `#[orewyn::conduit]` | `conduit_gifts`; `conduit_reaches` says how far. `conduit_hunts`, `conduit_finds`, `conduit_keeps` and `conduit_wets` say which mob it attacks, from a frame of `CONDUIT_HUNT_FRAME` |
| `#[orewyn::enchant_offers]` | `Enchanting::offers` with the seed as an `i32`; `Enchanting::bookshelves` counts the shelves around the table |

[`plugin.rs`](src/plugin.rs) has the whole handlers, and [`plugin/load.rs`](src/plugin/load.rs) fills the four from the data.
