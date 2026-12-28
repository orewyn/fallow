<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-mobs

by orewyn

The part `fallow-mobs`: what vanilla's animals, bats, bees, fish and squid want. They stroll, look around, follow food and their parents, breed, panic, sit and follow their owner, and appear by themselves as in vanilla. A bone tames a wolf, shears take what vanilla's take, and sheep graze, chickens lay, armadillos roll up and rabbits hop. A polar bear rears up and bites who comes near its cub, and hunts foxes. A wolf that a player hurts chases and bites them for 20 to 39 seconds, with the wolves near it. A tamed wolf never turns on its owner. Cod or salmon tames a cat, which then sits on command, follows its owner and breeds. On 7 mornings in 10 it leaves a gift for an owner who slept the night beside it. A wild cat keeps away from players, and a player who sprints or rides scares it off its fish. Fish also wins the trust of an ocelot, which then no longer runs. A bee flies about, gathers nectar at flowers and takes it into a hive, which orewyn keeps. A bat hangs under a full block, flies off when a player comes within 4 blocks or hurts it, flutters about and hangs again.

The plugin chooses what each mob does, which animals appear where and the rules of their bodies: breeding, taming, shearing, grazing and laying. orewyn keeps the body: health, damage, the drops of a death, saving and paths.

## Run the plugin

The plugin provides `orewyn:mobs/api`. A world names it in place of `vanilla:mobs`, and it takes the permissions `host:mobs/ground` and `host:instance/read`.

```toml
[worlds."orewyn:world"]
physics = "vanilla:physics"
mobs = "fallow:mobs"
```

A world that uses it cannot turn it off while it runs.

## Which mobs appear

A world that uses the plugin spawns by its lists, not by those of the vanilla data: every vanilla animal, in the spawn cycle and in new chunks. An animal that the plugin does not run, such as a horse, appears and stands still. No monster appears by itself ([#10](https://github.com/orewyn/fallow/issues/10)). The lists name vanilla's biomes, so a biome of a data pack gets no animals.

## Turn one mob off

Each mob has a plugin ID of its own. The change applies at the next start. A mob that is off stands still, and still appears. Shears still take from it.

```toml
[plugins]
"fallow:mobs/wolf" = false
```

The mobs are `armadillo`, `bat`, `bee`, `cat`, `chicken`, `cod`, `cow`, `glow_squid`, `goat`, `mooshroom`, `ocelot`, `pig`, `polar_bear`, `pufferfish`, `rabbit`, `salmon`, `sheep`, `squid`, `tropical_fish` and `wolf`.

## Use the behaviours in your plugin

With the feature `library` the package exports no plugin. An `Animal` is numbers and food, so you can change them. This pig follows gold:

```rust,ignore
const GOLD_PIG: Kind = Kind::Walks(Animal {
    food: &["minecraft:gold_ingot"],
    feeds: &["minecraft:gold_ingot"],
    ..PIG
});
```

`mob_types` or `Kind::mob_type` answers `types`, `spawn_lists` answers `spawns` and `Kind::mind` gives each mob its mind. A plugin with wolves also passes each batch through `call_packs` before the minds choose, or a hurt wolf calls no other. [`examples/herd`](../../examples/herd/src/lib.rs) is the whole plugin. Its pigs appear where vanilla's do, as it keeps only them in the lists.

Each `MobType` carries its `MobRules`. `BREEDING`, `GRAZING`, `shearing` and `laying` are the rules of vanilla, so you can change one and keep the rest. These pigs have babies that are grown after one minute:

```rust,ignore
let pig = GOLD_PIG.mob_type("pig");
let breeding = Some(Breeding { growth: 1_200, ..BREEDING });
let quick = MobType { rules: MobRules { breeding, ..pig.rules }, ..pig };
```

A type that your plugin does not list in `types` has no rules in your world: shears take nothing from it.

## What is missing

- A polar bear sees its targets through walls.
- Cats and ocelots do not hunt, sneak or leap, and a cat does not lie on beds or sit on chests. A walking player does not startle one that comes to fish.
- Stray cats of villages and wild ocelots do not appear by themselves.
- A bat takes off without a sound, and it flies slower than in vanilla. Both need orewyn.
- Monsters do not appear by themselves, and monsters and villagers stand still, in a world that names `fallow:mobs`. Keep `vanilla:mobs` if you need them ([#10](https://github.com/orewyn/fallow/issues/10), [#11](https://github.com/orewyn/fallow/issues/11)).
- Bees do not sting and grow no crops ([#276](https://github.com/orewyn/fallow/issues/276)). orewyn runs the hives and villagers' trade ([#385](https://github.com/orewyn/fallow/issues/385), [#386](https://github.com/orewyn/fallow/issues/386)).
- An angry wolf does not look angry, and a sitting wolf that is hurt stays sitting. Both need orewyn ([orewyn#2111](https://github.com/orewyn/orewyn/issues/2111), [orewyn#2291](https://github.com/orewyn/orewyn/issues/2291)).
- The anger is in the plugin's memory: a restart or a reload of the plugin calms every wolf.
