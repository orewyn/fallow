<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-growth

by Orewyn

The rules are those of vanilla. With the feature `library` it exports no plugin, so any plugin can link `Growth`. Where vanilla goes by a block tag, such as what a crop can stand on, the rules follow the tags of the world's data packs. The part `fallow-growth`: crops, stems, sugar cane, cactus, bamboo, kelp and vines, saplings and trees, grass, nylium and mushrooms, leaf decay, ice and snow melting, budding amethyst, turtle and sniffer eggs, frogspawn, and bone meal, which on grass brings up the flowers of the biome and on a tall flower drops one more.

## Run the plugin

The plugin claims hooks of the blocks, so Orewyn's rules do not run for those. It reads the vanilla data on its first call, so it needs raised limits.

```toml
[plugins."fallow:growth"]
raise-limits = true
```

## Eggs

- Turtle eggs on sand crack on a random tick, almost always before dawn and seldom at other times, and hatch into baby turtles that keep the eggs' place as their home.
- Players and mobs that step or land on turtle eggs break them. Turtles and bats break none, zombies break none by landing, and other mobs break them only with the game rule `mob_griefing`.
- A sniffer egg hatches into a snifflet after three stages, in half the time on moss.
- Frogspawn hatches into two to five tadpoles.

The plugin summons the young, so orewyn's mobs run them.

## What Orewyn still does

- Bone meal on the blocks that also do something else when clicked, such as sweet berry bushes and cave vines, and on those without a `use` claim; bone meal from a dispenser or a plugin.
- The ticks that a change next to a block schedules, and the breaking of blocks that lose their support.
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
