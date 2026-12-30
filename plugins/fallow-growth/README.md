<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-growth

by Orewyn

The part `fallow-growth`: crops, stems, sugar cane, cactus, bamboo, kelp and vines, saplings and trees, grass, nylium and mushrooms, leaf decay, ice and snow melting, budding amethyst,
chorus flowers, coral dying out of water, pointed dripstone, sulfur spikes and icicles, turtle and sniffer eggs, frogspawn, and bone meal, which on grass brings up the flowers of the biome and on a tall flower drops one more. It also grows the tree of a sapling, propagule, azalea or mushroom at once, when a plugin asks with `ctx.grow_tree`. The rules are those of vanilla. With the feature `library` it exports no plugin, so any plugin can [link `Growth`](#use-it-from-another-plugin). Where vanilla goes by a block or fluid tag, such as what a crop can stand on or what keeps farmland wet, the rules follow the tags of the world's data packs.

## Run the plugin

The plugin claims hooks of the blocks, so Orewyn's rules do not run for those. It reads the vanilla data on its first call, so it needs raised limits.

```toml
[plugins."fallow:growth"]
raise-limits = true
```

Orewyn keeps rules of its own for the hooks that no plugin claims. With `"vanilla:growth" = false` under `[plugins]` and this plugin off, nothing grows.

## Use it from another plugin

Depend on `fallow-growth` with the feature `library`, claim the blocks of your own, and call the hook of `Growth` that matches. [`examples/greenhouse`](../../examples/greenhouse) gives bone meal to what stands on a lapis block:

```rust
use fallow_growth::Growth;

#[orewyn::use_block]
fn feed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, _used: BlockUse, _item: &str) -> bool {
    // `self.growth` is a `Growth`, which keeps the vanilla data that it read.
    self.growth.bone_meal(ctx, level, BlockPos::new(at.x, at.y + 1, at.z))
}
```

## Projectiles

The plugin claims the projectile hits of chorus flowers, pointed dripstone, sulfur spikes and amethyst. A projectile breaks a chorus flower, a fast trident breaks dripstone and a sulfur spike, and amethyst chimes. Nothing breaks while `projectiles_can_break_blocks` is off, or for a mob's projectile while `mob_griefing` is off. A plugin that links the part calls `fallow_growth::struck` from `#[orewyn::struck]`.

## Eggs

- Turtle eggs on sand crack on a random tick, almost always before dawn and seldom at other times, and hatch into baby turtles that keep the eggs' place as their home.
- Players and mobs that step or land on turtle eggs break them. Turtles and bats break none, zombies break none by landing, and other mobs break them only with the game rule `mob_griefing`.
- A sniffer egg hatches into a snifflet after three stages, in half the time on moss.
- Frogspawn hatches into two to five tadpoles.

The plugin summons the young, so orewyn's mobs run them.

## What Orewyn still does

- Bone meal on the blocks that also do something else when clicked, such as sweet berry bushes and cave vines, and on those without a `use` claim; bone meal from a dispenser or a plugin.
- The ticks that a change next to a block schedules, and the breaking of blocks that lose their support.
- The falling of dripstone, spikes and icicles, and how thick each part of a column is.
- Filling a cauldron from a drip, in the tick that the stalactite schedules on it.
- Copper, which [`fallow-copper`](../fallow-copper) replaces.

## Held to vanilla

`tests/vanilla/` holds cases of bone meal, grass and leaf decay with [recordings of the vanilla server](../../docs/guides/recordings.md). The tests play them on an instance with the plugin.

## Differences

- Eggs crack and hatch with no sound, because a block hook plays none ([orewyn#2547](https://github.com/orewyn/orewyn/issues/2547)).
- A falling block does not break frogspawn.
- Turtle eggs hatch at their hour in every dimension.
- Growth raises no block events, so no plugin can cancel it.
- Vines and crops see day and night without dusk and dawn.
- Bone meal on grass places no flowers of a biome from a data pack, and a data pack that
  changes the feature tag `can_spawn_from_bone_meal` is not followed.
- A grass block is covered by any full block but glass.
- Bone meal is taken in creative too.
- A drip stops only at a full block, where vanilla also stops at a part that covers the middle,
  such as a slab.
