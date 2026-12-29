# Example: chest loot from another plugin

A plugin that links the library [`fallow-loot`](../../plugins/fallow-loot) and not the plugin `fallow:loot`. `/stock <x> <y> <z>` fills the chest there from its loot table before anyone opens it, such as the supply chest of an arena, and `/peek <x> <y> <z>` says what it holds, with a `*` at an enchanted item:

```text
holds 3:minecraft:bread:2 11:minecraft:enchanted_book*:1
```

The call is in [`src/lib.rs`](src/lib.rs): `fill_chest` with a world and a block. The chest changes at the end of the tick.

Test it with `cargo orewyn test` in this folder.
