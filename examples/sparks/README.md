# fallow-example-sparks

Using a magma block sets what lies near it alight, as lava would.

The plugin links [`fallow-fire`](../../plugins/fallow-fire) with the feature `library`, so it runs alone or beside `fallow:fire`. `Fire` keeps the vanilla data that it reads, so one value serves every call:

```rust
self.fire.random_tick(ctx, level, at);
```

This is one random tick of lava at `at`. The first call only reads the data. `Fire::scheduled_tick` is one tick of a flame. Call `Fire::watch` every tick, or a positive `fire_spread_radius_around_player` stops all fire.

Its manifest asks for the vanilla data, which the rules read, for 512 MiB and for the positions of the players.
