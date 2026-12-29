<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-mobs

by orewyn

The part `fallow-mobs`: what vanilla's animals, bats, bees, fish, squid and first [monsters](#monsters) want, and how villagers [live](#villagers-live-by-the-time-of-day) and [trade](#villagers-trade). The animals stroll, look around, follow food and their parents, breed, panic, sit and follow their owner, and appear by themselves as in vanilla. A bone tames a wolf, shears take what vanilla's take, and sheep graze, chickens lay, armadillos roll up and rabbits hop. A polar bear rears up and bites who comes near its cub, and hunts foxes. A wolf that a player hurts chases and bites them for 20 to 39 seconds, with the wolves near it. A tamed wolf never turns on its owner. Cod or salmon tames a cat, which then sits on command, follows its owner and breeds. On 7 mornings in 10 it leaves a gift for an owner who slept the night beside it. A wild cat keeps away from players, and a player who sprints or rides scares it off its fish. Fish also wins the trust of an ocelot, which then no longer runs. A bee flies about, gathers nectar at flowers and takes it into a hive, which orewyn keeps unless the plugin [runs the hives](#hives). A bat hangs under a full block, flies off when a player comes within 4 blocks or hurts it, flutters about and hangs again.

The plugin chooses what each mob does, which animals appear where and the rules of their bodies: breeding, taming, shearing, grazing and laying. orewyn keeps the body: health, damage, the drops of a death, saving and paths.

## Monsters

A zombie or a creeper goes for the nearest player that it sees, from 35 and from 16 blocks, and for whoever hurts it. It forgets a player that it has not seen for 3 seconds. A hurt zombie calls the zombies near it. It breaks wooden doors in a hard world and burns in daylight. A creeper swells beside its player and explodes, calms down when they get away and runs from cats and ocelots. Slimes and magma cubes jump at a player and hurt whom they touch, by their size.

The instance keeps the caps and despawning of vanilla, sizes and splits the cubes, lights a creeper on flint and steel, and runs monster spawners. Spawners bring mobs with the minds of this plugin. They move into the part with [#444](https://github.com/orewyn/fallow/issues/444).

## Run the plugin

The plugin provides `orewyn:mobs/api`. A world names it in place of `vanilla:mobs`, and it takes the permissions that its manifest asks for. The package is one component with the villager trade and the hives, so each of its plugins requests what all of them need: see [`orewyn.toml`](orewyn.toml).

```toml
[worlds."orewyn:world"]
physics = "vanilla:physics"
mobs = "fallow:mobs"
```

A world that uses it cannot turn it off while it runs.

## Hives

The plugin runs beehives and bee nests in place of orewyn when you turn orewyn's off and say so:

```toml
[plugins]
"vanilla:hives" = false

[plugins."fallow:mobs"]
hives = true
```

Set both. With `vanilla:hives` on, the time of each bee counts twice. With `hives` off, no bee goes into a hive and no hive gives honey.

A bee with nectar stays 2,400 ticks and comes out with one level of honey for the hive, sometimes two. One without nectar stays 600 ticks. Bees stay in at night and in rain, and while a full block is before the entrance. A hive takes three bees. Shears cut three combs out of a full hive, and a glass bottle takes its honey. A broken hive still lets its bees out.

The bees are in the block entity, under vanilla's `bees` key, so a world that orewyn or vanilla saved keeps them. The plugin counts the bees of the hives that are at most 10 chunks from a player.

## Villagers live by the time of day

In a world that names `fallow:mobs`, a villager walks about by day, meets at a bell at noon and sleeps in its bed at night. It takes the nearest free bed and bell within 48 blocks as its own, and a villager that dies leaves them free. It opens the wooden doors on its way and closes them behind it. It runs from zombies, illagers, vexes, ravagers and zoglins, and from whoever hurts it. A player who rings a bell sends the villagers within 32 blocks to their beds for 15 seconds.

| Time of day | What a villager does |
|---|---|
| 10 to 9,000 | Walks about |
| 9,000 to 11,000 | Meets at its bell; a baby walks about |
| 11,000 to 12,000 | Walks about |
| 12,000 to 10 | Sleeps |

`"fallow:mobs/villager" = false` turns the villager off: it stands still and does not trade.

Not as in vanilla:

- A villager has no job yet ([#249](https://github.com/orewyn/fallow/issues/249)), so it does not work, and it does not breed, gossip or summon golems.
- Only a player's use rings the bell for them: not an arrow or redstone.
- A player can trade with a sleeping villager, and a villager does not stop to trade.
- After a restart a villager takes the nearest bed and bell again, which may be others.
- The hours and beds do not come from a data pack.

## Villagers trade

The plugin `fallow:mobs/villager` runs the trade of villagers, of every world and whatever provides its mobs. Turn orewyn's trade off, or both answer a use:

```toml
[plugins]
"vanilla:trading" = false
```

A villager draws its offers at its first use and keeps them, with its level and experience, in vanilla's keys of its saved data (`VillagerData`, `Xp`, `Offers`). A world that vanilla or orewyn saved keeps its trades. A trade counts the use, gives the villager experience, drops experience orbs, counts the statistics, gives the advancements `adventure/trade` and `adventure/trade_at_world_height` and levels the villager up. `"fallow:mobs/villager" = false` turns the villager off, with its trade.

As in orewyn:

- No offer is restocked, demand is not worked out again, and gossip and the hero effect move no price.
- A trade that runs a loot function, such as an enchanted book or a map, is left out.

Not as in orewyn:

- The last name tag or villager spawn egg of a stack also opens the screen.
- The level badge of a villager changes for a player who already sees it only when it comes into view again ([orewyn#2415](https://github.com/orewyn/orewyn/issues/2415)).
- The offers come from the vanilla data, not from a data pack.
- An advancement of a data pack with a `villager_trade` trigger is not given ([orewyn#2408](https://github.com/orewyn/orewyn/issues/2408)).

## Which mobs appear

A world that uses the plugin spawns by its lists, not by those of the vanilla data: every vanilla animal and monster, in the spawn cycle and, for animals, in new chunks. A mob that the plugin does not run, such as a horse or a skeleton, appears and stands still. Ocelots appear in jungles, where vanilla lists them with the monsters, as rarely as in vanilla. Once a minute a stray cat is tried 8 to 31 blocks from a player on x and z: it appears where more than 4 beds are within 48 blocks and fewer than 5 cats. The lists name vanilla's biomes, so a biome of a data pack gets no mobs.

## Turn one mob off

Each mob has a plugin ID of its own. The change applies at the next start. A mob that is off stands still, and still appears. Shears still take from it.

```toml
[plugins]
"fallow:mobs/wolf" = false
```

The mobs are `armadillo`, `bat`, `bee`, `cat`, `chicken`, `cod`, `cow`, `creeper`, `glow_squid`, `goat`, `magma_cube`, `mooshroom`, `ocelot`, `pig`, `polar_bear`, `pufferfish`, `rabbit`, `salmon`, `sheep`, `slime`, `squid`, `tropical_fish`, `villager`, `wolf` and `zombie`.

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

A monster is an `Animal` with a `hostile`. These zombies see a player from 64 blocks and do not burn. [`examples/horde`](../../examples/horde/src/lib.rs) is the whole plugin.

```rust,ignore
const RUNNER: Kind = Kind::Walks(Animal {
    speed: 0.3,
    hostile: Some(&Hostile {
        monster: Monster {
            follow_range: 64.0,
            armor: 2.0,
            experience: [5, 12],
            undead: true,
            burns: false,
            alerts: true,
        },
        baby_speed: 1.5,
        swells: None,
    }),
    ..ZOMBIE
});
```

A type that your plugin does not list in `types` has no rules in your world: shears take nothing from it.

A `Townsfolk` is the mind of a mob that lives by the time of day: you give it its bed, its bell, its `Activity` and what it runs from, and carry out its `door_moves`. A `Village` does all of that for the villagers of a plugin's worlds.

The module `hives` holds the rules of hives. `Hives` runs them for the plugin that calls it, `harvest` takes the honey of a full hive, and `Hive`, `bees`, `advance`, `stays_in`, `door` and `honey_after` ask the instance nothing. [`examples/apiary`](../../examples/apiary) reads a hive with them.

`Merchant` reads the trade in the data of any entity, `draw` gives the offers of a job and level, `Merchant::menu` makes the trade screen and `Merchant::take` counts a trade. [`examples/trading`](../../examples/trading/src/lib.rs) runs a shop with them.

## What is missing

- A polar bear sees its targets through walls.
- Cats and ocelots do not hunt, sneak or leap, and a cat does not lie on beds or sit on chests. A walking player does not startle one that comes to fish.
- A stray cat counts a bed that no villager claimed, so more than 4 beds that players put down bring cats too ([#249](https://github.com/orewyn/fallow/issues/249)).
- A bat takes off without a sound, and it flies slower than in vanilla. Both need orewyn.
- Of the monsters, only zombies, creepers, slimes and magma cubes have minds. The others appear and stand still.
- A zombie goes for no villager, golem or turtle ([#243](https://github.com/orewyn/fallow/issues/243)). Monsters are born with no armour or weapon of their own, and the difficulty changes nothing of them ([#250](https://github.com/orewyn/fallow/issues/250)).
- A monster sees past no slab or fence, and a creeper does not leap.
- Bees do not sting and grow no crops, and a harvest angers none, with smoke or without ([#276](https://github.com/orewyn/fallow/issues/276)).
- With `hives = true`, a dispenser takes no honey from a hive ([#410](https://github.com/orewyn/fallow/issues/410)).
- The plugin assumes vanilla's simulation distance of 10 chunks: the SDK does not tell it the instance's.
- An angry wolf does not look angry, and a sitting wolf that is hurt stays sitting. Both need orewyn ([orewyn#2111](https://github.com/orewyn/orewyn/issues/2111), [orewyn#2291](https://github.com/orewyn/orewyn/issues/2291)).
- The anger is in the plugin's memory: a restart or a reload of the plugin calms every wolf.
