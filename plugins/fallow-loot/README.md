<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-loot

by Orewyn

The library of the part `fallow-loot`: The loot of structure chests.

The plugin `fallow:loot` claims the `loot` hook of every container that can hold a loot table: chests, trapped and copper chests, barrels, shulker boxes, dispensers, droppers, hoppers, crafters, decorated pots, chest and hopper minecarts and chest boats. Orewyn asks it before such a container is first used: a player opens it, a hopper or dropper moves items, it breaks or a plugin writes to it. The container then gets the loot of its own table and seed, in vanilla's slots, with the luck of the player who opened it and the advancement for generating loot. No `[plugins]` key is needed: a claimed container is filled whether `vanilla:loot` is on or off.

`fill_chest` fills a container before anyone uses it, such as the supply chest of an arena; [`examples/loot`](../../examples/loot) calls it from a command of another plugin. The library is `no_std` on the Orewyn SDK and exports no plugin.

```rust
# use fallow_loot::fill_chest;
# use orewyn::prelude::*;
# fn stock(ctx: &mut Ctx, world: WorldHandle) -> Result<(), Error> {
let filled = fill_chest(ctx, world, [0, 64, 0])?;
# let _ = filled;
# Ok(())
# }
```

The call needs a world-aware plugin with the permissions `host:blocks/read` and `host:loot/write`. The block changes at the end of the tick.

## What differs from vanilla

- **Treasure maps** in the loot stay blank ([orewyn#3185](https://github.com/orewyn/orewyn/issues/3185)).
- **A plugin that destroys or reads a container.** `level.destroy` of another plugin's block rule does not fill it first, and a plugin that reads an unfilled container gets the loot at its next read ([Orewyn's record of the decision](https://github.com/orewyn/orewyn/blob/main/docs/adr/ADR-1620-plugins-claim-the-loot-of-containers.md)).
