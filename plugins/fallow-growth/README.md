<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-growth

by Orewyn

The part `fallow-growth`: crops, stems, sugar cane, cactus, bamboo, kelp and vines, saplings and trees, grass, nylium and mushrooms, leaf decay, ice and snow melting, the ice, snow layers and filled cauldrons that the weather leaves, budding amethyst,
farmland that falling players and mobs trample, eyeblossoms that open at night, in the ground and in a pot, dried ghasts, chorus flowers, coral dying out of water, pointed dripstone, sulfur spikes and icicles, drips that fill a cauldron, turtle and sniffer eggs, frogspawn, and bone meal, which on grass brings up the flowers of the biome and on a tall flower drops one more. Bone meal comes from a hand, a dispenser or a plugin. What grows, spreads, fades and decays raises the `orewyn:block/*` event of it, which another plugin can cancel. It also grows the tree of a sapling, propagule, azalea or mushroom at once, when a plugin asks with `ctx.grow_tree`. The rules are those of vanilla. With the feature `library` it exports no plugin, so any plugin can [link `Growth`](#use-it-from-another-plugin). Where vanilla goes by a block or fluid tag, such as what a crop can stand on or what keeps farmland wet, the rules follow the tags of the world's data packs.

## Run the plugin

The plugin claims hooks of the blocks, so Orewyn's rules do not run for those. It reads the vanilla data on its first call, so it needs raised limits.

```toml
[plugins."fallow:growth"]
raise-limits = true
```

Without this plugin nothing here grows or decays, and nobody picks berries, and there is no setting to turn it on or off in Orewyn. The plugin also reads who is online, to show the particle of an eyeblossom.

## Use it from another plugin

Depend on `fallow-growth` with the feature `library`, claim the blocks of your own, and call the hook of `Growth` that matches. Request the permissions of [`orewyn.toml`](orewyn.toml) that your calls reach, `host:players/read` and `host:display/write` among them. [`examples/greenhouse`](../../examples/greenhouse) gives bone meal to what stands on a lapis block:

```rust
use fallow_growth::Growth;

#[orewyn::use_block]
fn feed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, _used: BlockUse, _item: &str) -> bool {
    // `self.growth` is a `Growth`, which keeps the vanilla data that it read.
    self.growth.bone_meal(ctx, level, BlockPos::new(at.x, at.y + 1, at.z))
}
```

## Weather

The plugin holds Orewyn's claim `weather-ticks`, so Orewyn forms no ice or snow and fills no cauldron. Orewyn picks the columns. In a cold biome and low block light, water sources freeze from the edges, also in dry weather. While it snows, snow layers pile up to the game rule `max_snow_accumulation_height`, only where snow can lie. Rain fills an empty or water cauldron one time in 20, and snow an empty or powder snow cauldron one time in 10. One plugin alone can hold the claim. A plugin that links the part and claims `weather-ticks` calls `Growth::weather_tick` from `#[orewyn::weather_tick]`.

## Projectiles

The plugin claims the projectile hits of chorus flowers, pointed dripstone, sulfur spikes and amethyst. A projectile breaks a chorus flower, a fast trident breaks dripstone and a sulfur spike, and amethyst chimes. Nothing breaks while `projectiles_can_break_blocks` is off, or for a mob's projectile while `mob_griefing` is off. A plugin that links the part calls `fallow_growth::struck` from `#[orewyn::struck]`.

## By hand

- A right click picks a sweet berry bush from age 2, which drops the berries of the loot table `harvest/sweet_berry_bush` and sets the bush to age 1. Bone meal on a bush at age 2 grows it instead.
- A right click picks the glow berries of cave vines and of their plant, by the loot table `harvest/cave_vine`.
- Shears stop the growth of the tip of kelp, cave vines, twisting vines and weeping vines: it takes age 25 and the shears wear by one. A player who sneaks shears cave vines that hold berries without picking them.

Nothing drops while `block_drops` is off. A plugin that links the part calls `fallow_growth::pick` from `#[orewyn::use_block]`, and gives `orewyn:player/use-item-on-block` and each tick to a `fallow_growth::Shears`. Shears in the off hand cut nothing.

## Eggs

- Turtle eggs on sand crack on a random tick, almost always before dawn and seldom at other times, and hatch into baby turtles that keep the eggs' place as their home.
- Players and mobs that step or land on turtle eggs break them. Turtles and bats break none, zombies break none by landing, and other mobs break them only with the game rule `mob_griefing`.
- A sniffer egg hatches into a snifflet after three stages, in half the time on moss.
- Frogspawn hatches into two to five tadpoles.

The plugin summons the young, so orewyn's mobs run them.

## Farmland

A player who falls on farmland may trample it into dirt, and so may a mob while the game rule `mob_griefing` is on. The chance is the fall in blocks less a half. Small mobs such as chickens and rabbits never do. A plugin keeps the farmland by cancelling the `orewyn:block/fade` event of it.

## Shape

The plugin claims the shape updates of the blocks that it gives a scheduled tick: leaves, sugar cane, cactus, bamboo, kelp, vines that grow in a line, farmland, paths, coral and frosted ice. A change beside one, and setting one other than leaves or kelp, schedules that tick. A change beside one also turns a part of a plant into its head or body, and breaks coral that lost its floor or wall.

## What Orewyn still does

- The breaking of blocks that lose their support, of those whose shape the plugin does not claim.
- The falling of dripstone, spikes and icicles, and how thick each part of a column is.
- Where a player's block is placed and how it then stands, such as the side that a dried ghast faces.
- Copper, which [`fallow-copper`](../fallow-copper) replaces.

## Held to vanilla

`tests/vanilla/` holds cases of bone meal, grass, snow, leaf decay, plants that lose their support, coral, drips, speleothem growth and eyeblossoms with [recordings of the vanilla server](../../docs/guides/recordings.md). The tests play them on an instance with the plugin.

## Differences

- A baby mob and a small slime trample farmland as often as a grown mob of their kind.
- Eyeblossoms follow the clock in every dimension but the Nether and the End.
- Eggs crack and hatch with no sound, because a block hook plays none ([orewyn#2547](https://github.com/orewyn/orewyn/issues/2547)).
- A falling block does not break frogspawn.
- Turtle eggs hatch at their hour in every dimension.
- Vines and crops see day and night without dusk and dawn.
- Bone meal on grass places no flowers of a biome from a data pack, and a data pack that
  changes the feature tag `can_spawn_from_bone_meal` is not followed.
- A grass block is covered by any full block but glass.
- A drip stops only at a full block, where vanilla also stops at a part that covers the middle,
  such as a slab.
