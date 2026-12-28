# fallow-example-grove

`/grove <pos>` grows an oak at `pos` and buries a large vein of diamond ore 8 blocks under it.

The plugin links the generator of [`fallow-world-gen`](../../plugins/fallow-world-gen) and `place` of [`fallow-commands`](../../plugins/fallow-commands), each with the feature `library`, so it runs alone. The same calls place any configured feature, such as `minecraft:ore_iron` or `minecraft:fancy_oak`, and `Placing::Structure` places a structure:

```rust
let what = Placing::Feature("minecraft:oak");
let said = place(ctx, &mut self.generators, cmd.world(), [x, y, z], what)?;
```

Its manifest asks for the vanilla data, which the generator reads, and for 512 MiB.
