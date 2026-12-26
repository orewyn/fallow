# Example: fishing from another plugin

A plugin that links the rules of [`fallow-fishing`](../../plugins/fallow-fishing) and not the plugin `fallow:fishing`. `/spot <x> <y> <z>` answers how a bobber in that block would do:

```text
open water, a bite after 412 ticks
```

The call is in [`src/lib.rs`](src/lib.rs): `is_open_water` over the blocks of the world, then `Line::tick` once for each tick. A waterlogged block counts as closed, because the SDK does not say whether it has a collision box.

Test it with `cargo orewyn test` in this folder.
