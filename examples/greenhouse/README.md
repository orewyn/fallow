# fallow-example-greenhouse

Using a lapis block gives one dose of bone meal to the block on it, such as a crop or a sapling.

The plugin links [`fallow-growth`](../../plugins/fallow-growth) with the feature `library`, so it runs alone or beside `fallow:growth`. `Growth` keeps the vanilla data that it reads, so one value serves every call:

```rust
let taken = self
    .growth
    .bone_meal(ctx, level, BlockPos::new(at.x, at.y + 1, at.z));
```

It returns whether the block takes bone meal. The other calls are `random_tick`, `scheduled_tick`, `shape_changed`, `placed`, `stepped_on` and `fallen_on`, one for each block hook.

What `fallow:growth` grows raises `orewyn:block/grow`. The plugin cancels it where a sponge lies two blocks below, in the default world.

Its manifest asks for the vanilla data, which the rules read, and for 512 MiB.
