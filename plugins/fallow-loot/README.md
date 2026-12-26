<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-loot

by orewyn

The library of the part `fallow-loot`: The loot of structure chests.

`fill_chest` fills a container that still names its loot table, as a chest of a structure does until it is first used: a chest (also a double one), a barrel, a shulker box, a dispenser, a dropper or a hopper. The plugin `fallow:loot` in `src/plugin.rs` calls it when a player opens a container; [`examples/loot`](../../examples/loot) calls it from a command of another plugin. The library is `no_std` on the orewyn SDK and exports no plugin.

```rust
# use fallow_loot::fill_chest;
# use orewyn::prelude::*;
# fn stock(ctx: &mut Ctx, world: WorldHandle) -> Result<(), Error> {
let filled = fill_chest(ctx, world, [0, 64, 0])?;
# let _ = filled;
# Ok(())
# }
```

The call needs a world-aware plugin with the permissions `host:blocks/read`, `host:blocks/write` and `host:loot/write`. The block changes at the end of the tick.

## Run the plugin

orewyn fills these chests itself until its part is off:

```toml
[plugins]
"vanilla:loot" = false

# An extension runs in the default world only unless its worlds are listed.
[plugins."fallow:loot"]
worlds = ["orewyn:*"]
```

With `vanilla:loot` still on, orewyn fills the chest and the plugin writes its own spread of the same items over it.

## What differs from vanilla

The items and their number are those of vanilla's roll of the chest's table and seed. These wait for the SDK:

- **Slots.** The stacks are spread by vanilla's rule, but not into the same slots. A chest without a seed is seeded by its table and place, not by the world's random sequence.
- **A chest that nobody opened.** With `vanilla:loot` off, breaking it drops no loot, and a hopper, a dropper or a minecart with a chest gets none.
- **The opener.** The luck of the player does not count, and the advancement for generating loot is not given.
