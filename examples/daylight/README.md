# Example: the day from another plugin

A plugin that links the rules of [`fallow-daylight`](../../plugins/fallow-daylight) and not the plugin `fallow:daylight`. The day passes and the weather changes in `orewyn:world`, and in no other world.

The calls are in [`src/lib.rs`](src/lib.rs): `Daylight::add` once for each world, then `Daylight::tick` once for each tick. Turn off orewyn's own day, else both run:

```toml
[plugins]
"vanilla:daylight" = false
```

Test it with `cargo orewyn test` in this folder.
