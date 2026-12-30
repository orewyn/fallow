# fallow-example-restless-gold

A gold block that is used jumps to a free place nearby, as a dragon egg does.

The plugin links [`fallow-block-uses`](../../plugins/fallow-block-uses) with the feature `library`, so it runs alone or beside `fallow:block-uses`:

```rust
fallow_block_uses::jump(ctx, level.world(), at)
```

`jump` moves whatever block is at `at` and shows its trail. It returns `false` when it found no free place.
