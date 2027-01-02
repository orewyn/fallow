<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-mobs

by Orewyn

The part `fallow-mobs`: what vanilla's animals, axolotls, bats, bees, fish, squid, [golems](#golems) and first [monsters](#monsters) want, and how villagers [live](#villagers-live-by-the-time-of-day) and [trade](#villagers-trade). The animals stroll, look around, follow food and their parents, breed, panic, sit and follow their owner, and appear by themselves as in vanilla. What each animal eats and follows is the item tag that vanilla uses, such as `#minecraft:cow_food`, so a data pack can add to it. A bone tames a wolf, shears take what vanilla's take, and sheep graze, chickens lay, armadillos roll up and rabbits hop. A polar bear rears up and bites who comes near its cub, and hunts foxes. A fox runs from a player who does not sneak, and from wolves and polar bears. It pounces on chickens and rabbits, picks up items and carries them, drops what it holds for berries, picks the berries of a sweet berry bush and sleeps by day under a block. A cub trusts the players who fed its parents and does not run from them. A wolf that a player hurts chases and bites them for 20 to 39 seconds, with the wolves near it. A tamed wolf never turns on its owner. Unless it sits, it goes for what its owner hits and for a player who swings at its owner, but not for a creeper, a ghast or another pet of its owner. Two tamed wolves that eat meat or fish have a pup of the same owner. Its owner dyes its collar. Cod or salmon tames a cat, which then sits on command, follows its owner and breeds. On 7 mornings in 10 it leaves a gift for an owner who slept the night beside it. A wild cat keeps away from players, and a player who sprints or rides scares it off its fish. Fish also wins the trust of an ocelot, which then no longer runs. A bee flies about, gathers nectar at flowers and takes it into a [hive](#hives). Cod and tropical fish swim in schools of up to 8 and salmon in schools of up to 5: a fish with no school gathers the fish near it, and they follow it while it is within 11 blocks. A pufferfish puffs up in two steps when a player or a mob that is no water animal comes within 2 blocks, stings and poisons whom it touches while puffed up, and calms down once it is alone. A bat hangs under a full block, flies off when a player comes within 4 blocks, its block goes or it is hurt, flutters about at vanilla's speed and hangs again. It is heard taking off, unless it was hurt. A horse, donkey or mule is [tamed by riding](#horses-donkeys-and-mules).

The plugin chooses what each mob does, which animals appear where and the rules of their bodies: breeding, taming, shearing, brushing, grazing and laying. Orewyn keeps the body: health, damage, the drops of a death, saving and paths.

## Axolotls

An axolotl swims, walks on land and goes back to water within 6 blocks. It hunts cod, salmon, pufferfish, tropical fish, squid, glow squid and tadpoles within 8 blocks, then rests for 2,400 ticks. Someone who hurts it in water can make it play dead: it lies still for 200 ticks with Regeneration I. Out of water for 6,000 ticks, it dries out. A bucket of tropical fish breeds it and leaves a water bucket. One baby in 1,200 is blue. A player who kills what an axolotl within 20 blocks fought gets Regeneration I, 100 ticks more each time and at most 2,400, and loses Mining Fatigue.

## Monsters

A zombie or a creeper goes for the nearest player that it sees, from 35 and from 16 blocks, and for whoever hurts it. It sees as in vanilla: from its eyes to theirs, over a slab or a fence that ends below that line and not through a wall. A polar bear that guards its cubs or hunts foxes sees the same way. It forgets a player that it has not seen for 3 seconds. A hurt zombie calls the zombies near it. It breaks wooden doors in a hard world and burns in daylight. A creeper swells beside its player and explodes, calms down when they get away and runs from cats and ocelots. A husk is a zombie that the sun does not burn. Its bite also gives hunger, for 7 seconds for each whole point of local difficulty. Slimes and magma cubes jump at a player and hurt whom they touch, by their size.

The instance keeps the caps and despawning of vanilla, sizes and splits the cubes, and lights a creeper on flint and steel. `fallow:mobs/spawners` runs the [monster spawners](#monster-spawners).

## Piglins, brutes and hoglins

A piglin goes for the players it sees within 16 blocks, but for those who wear a piece of gold armour. A player who opens a chest or mines a block that piglins guard, such as gold, angers the piglins and brutes within 16 blocks, gold armour or not. A piglin brute goes for every player.

A piglin walks to a gold ingot on the ground, or takes one from a player who uses it on the piglin. It holds the ingot for 6 seconds and then throws what vanilla's `minecraft:gameplay/piglin_bartering` loot table gives, so a data pack changes the barter. A hit stops it, and it drops the ingot.

Piglins hunt hoglins, and hoglins go for players. A piglin runs from soul fire, soul torches and the other blocks of `#minecraft:piglin_repellents`, and a hoglin from those of `#minecraft:hoglin_repellents`. Outside the Nether a piglin or brute turns into a zombified piglin after 15 seconds, and a hoglin into a zoglin.

Not as in vanilla:

- A piglin or brute is born with no weapon or armour, and an admiring piglin shows no pose.
- A piglin takes only gold ingots. It keeps no gold nuggets or golden gear that it finds.
- Baby piglins do not play or ride hoglins, and hoglins do not breed or fling what they hit.
- A dead hoglin starts no dance, and piglins do not run from zombified piglins or the Wither.
- `IsImmuneToZombification` is not read.
- Zombified piglins and zoglins stand still.

## Skeleton traps

In a thunderstorm a strike now and then leaves a skeleton horse, with a hundredth of the local difficulty, and with none on a lightning rod or while the game rule `spawn_mobs` is off. A player who comes within 10 blocks springs it: a harmless bolt, and four skeletons on four horses. A trap that nobody meets is gone after 18,000 ticks. This happens in the worlds that name `fallow:mobs`.

To do it, the plugin takes each strike of a storm and strikes the same block itself. Other plugins hear that strike with the cause of a command, so one that cancels only the strikes of storms no longer stops it ([ADR-0690](../../docs/adr/ADR-0690-the-mobs-plugin-takes-the-strikes-of-storms.md)).

The skeletons' gear is never enchanted, and the horses are not tamed.

## Phantoms

Every one to two minutes, under a dark sky, phantoms may appear 20 to 34 blocks over a player who is at or above sea level with nothing overhead. The chance grows with `minecraft:time_since_rest` and the local difficulty, and starts after three days without sleep, which [`fallow:statistics`](../fallow-statistics) counts. One to four appear, by the difficulty, and they go when no player is near. The game rules `spawn_mobs`, `spawn_monsters` and `spawn_phantoms` hold them back, and so does peaceful. This happens in the Overworlds that name `fallow:mobs`.

To change how long a player can stay up, in ticks:

```toml
[plugins."fallow:mobs"]
phantoms_after = 72000
```

Phantoms that appear together stand a block apart. They hover until [their flight](https://github.com/orewyn/fallow/issues/282) is built. An Orewyn that still has its own phantom spawner ([Orewyn#3595](https://github.com/orewyn/orewyn/issues/3595)) spawns them as well. To get them only once with it, set `phantoms_after = 2147483647`.

## Monster spawners

`fallow:mobs/spawners` runs every monster spawner in place of Orewyn, as soon as the plugin is installed. It needs no setting. To give the spawners back to Orewyn:

```toml
[plugins]
"fallow:mobs/spawners" = false
```

A spawner works while a living player who is no spectator is within its range and the game rule `spawner_blocks_work` holds. It keeps the settings of its block entity, such as `SpawnData`, `SpawnPotentials`, `Delay` and `MaxNearbyEntities`. Orewyn applies the spawn rules of each type, owns and saves the mobs, and gives a spawner the mob of a spawn egg.

Two things differ from Orewyn's spawners. A spawner at its limit draws its next delay also where no place would fit, and a spawner in an unloaded chunk keeps its count only until the next start.

## Horses, donkeys and mules

- A wild one throws its rider off and runs about until it gives in. Each throw makes it likelier to give in the next time, and it always does by the twentieth.
- A tamed one takes a saddle, and the rider who steers moves it at its own speed and jump. orewyn sets a move that is faster back.
- A new horse has a speed, jump and health of its own. Every donkey and mule has one speed and jump.
- A horse wears horse armor. A donkey or mule takes a chest of 15 slots.
- Golden apples and golden carrots put a tamed one in love. Two horses have a foal, two donkeys have a foal, and a horse and a donkey have a mule. A mule has none. A foal is wild, and its speed, jump and health are about the mean of its parents'.

## Golems

A player or a dispenser builds a golem by setting the last block of its pattern, turned any way that vanilla finds it:

| Golem | Pattern under the carved pumpkin or jack o'lantern |
|---|---|
| Snow | Two snow blocks |
| Iron | A T of four iron blocks, with air beside its foot and above its arms |
| Copper | One block of copper, of any weathering, waxed or not |

The blocks go with their break effects and the golem appears. A player builds nothing out of blocks that they may not change. An iron golem that is built this way never turns on players. Each golem that is built counts for `summoned_entity` advancements of the players within 5 blocks, whether vanilla or a data pack gives them, such as `adventure/summon_iron_golem`. A copper golem has the weathering of its block. It leaves a copper chest in its place, which joins a single copper chest beside it that faces the same way. The two then take the less weathered block, without wax when only one had it. Commands and pistons that set a head build nothing, and `fallow:mobs/<golem>` does not turn building off. The Wither is not built by this plugin ([#309](https://github.com/orewyn/fallow/issues/309)).

An iron golem goes for the monsters it sees within 16 blocks, but creepers, and flings what it hits. It goes for whoever hurts it, and a hit on a villager angers the golems within 10 blocks. One that a player built (`PlayerCreated`) never turns on players. An iron ingot repairs 25 points of a hurt one, and clients show its cracks from its health. A villager has 20 points of health, so it can be hurt.

A snow golem throws snowballs at monsters within 10 blocks. It leaves snow where the biome is cold, while the game rule `mob_griefing` holds, and melts in hot biomes, rain and water.

## Take from mobs

A player takes these from a mob with the item in hand. A baby gives nothing, but a baby sulfur cube, axolotl or fish still goes into a bucket.

| Item | Mob | What the player gets |
|---|---|---|
| Bucket | Cow, mooshroom, goat | Milk |
| Bowl | Mooshroom | Mushroom stew |
| Brush | Armadillo | A scute on the ground. The brush loses 16 durability. |
| Shears | Sulfur cube | Its block |
| Shears | Copper golem | Its poppy |
| Bucket | Sulfur cube | The cube in a bucket, with its block, name and age |
| Water bucket | Cod, salmon, pufferfish, tropical fish, axolotl, tadpole | The mob in a bucket, with its name, looks and age |

Shears also take off a mob its saddle, harness, carpet or armour, and earn the advancements for it. Only its owner takes the armour off a wolf. Nothing comes off while the player sneaks, off a ridden mob or a trader, and the curse of binding holds outside creative mode. A leashed mob loses its gear before its lead, and the gear drops one block above its feet.

A dispenser with shears or a brush takes the same, and what shears take from a sheep, bogged, mooshroom or snow golem.

Shears on a sheep, bogged, mooshroom or snow golem follow the [shearing rules](#use-the-behaviours-in-your-plugin), which Orewyn carries out. A mob that is [off](#turn-one-mob-off) gives what Orewyn's rules say. A sulfur cube has no switch.

## Run the plugin

The plugin provides `orewyn:mobs/api`. A world names it, or its mobs stand still and none appear, and it takes the permissions that its manifest asks for. The package is one component with the villager trade and the hives, so each of its plugins requests what all of them need: see [`orewyn.toml`](orewyn.toml).

```toml
[worlds."orewyn:world"]
physics = "vanilla:physics"
mobs = "fallow:mobs"
```

A world that uses it cannot turn it off while it runs.

## Copper golems

A copper golem carries items from copper chests to chests and trapped chests, as in vanilla:

- It takes up to 16 items of one kind from the nearest copper chest, within 32 blocks to each side and 8 up or down.
- It puts them into a chest that is empty or holds the same item. It tries up to 10 chests, then rests.
- It weathers, a honeycomb waxes it and an axe scrapes it. An oxidized golem can turn into a statue, which keeps its name.

It does not find a new chest that nothing was ever put in: orewyn gives it no block entity yet ([orewyn#2610](https://github.com/orewyn/orewyn/issues/2610)).

## Hives

The plugin runs beehives and bee nests, with no setting, as Orewyn runs no hive.

A bee with nectar stays 2,400 ticks and comes out with one level of honey for the hive, sometimes two. One without nectar stays 600 ticks. Bees stay in at night and in rain, and while a full block is before the entrance. A hive takes three bees. Shears cut three combs out of a full hive, and a glass bottle takes its honey, by hand or from a dispenser. A broken hive still lets its bees out.

The bees are in the block entity, under vanilla's `bees` key, so a world that Orewyn or vanilla saved keeps them. The plugin counts the bees of the hives that are at most 10 chunks from a player.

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
- Only a player's use rings the bell for them: not an arrow or redstone. The plugin rings a bell that a projectile hits, on the sides that it swings to.
- A player can trade with a sleeping villager, and a villager does not stop to trade.
- After a restart a villager takes the nearest bed and bell again, which may be others.
- The hours and beds do not come from a data pack.

## Villagers trade

The plugin `fallow:mobs/villager` runs the trade of villagers, of every world and whatever provides its mobs. Orewyn has no trade of its own.

A villager draws its offers at its first use and keeps them, with its level and experience, in vanilla's keys of its saved data (`VillagerData`, `Xp`, `Offers`). A world that vanilla or Orewyn saved keeps its trades. A trade counts the use, gives the villager experience, drops experience orbs, counts the statistics, gives the advancements `adventure/trade` and `adventure/trade_at_world_height` and levels the villager up. `"fallow:mobs/villager" = false` turns the villager off, with its trade.

As in Orewyn:

- No offer is restocked, demand is not worked out again, and gossip and the hero effect move no price.
- A trade that runs a loot function, such as an enchanted book or a map, is left out.

Not as in Orewyn:

- The level badge of a villager changes for a player who already sees it only when it comes into view again ([Orewyn#2415](https://github.com/orewyn/orewyn/issues/2415)).
- The offers come from the vanilla data, not from a data pack.
- An advancement of a data pack with a `villager_trade` trigger is not given ([Orewyn#2408](https://github.com/orewyn/orewyn/issues/2408)).

## Which mobs appear

A world that uses the plugin spawns by its lists, not by those of the vanilla data: every vanilla animal and monster, in the spawn cycle and, for animals, in new chunks. A mob that the plugin does not run, such as a llama or a skeleton, appears and stands still. Ocelots appear in jungles, where vanilla lists them with the monsters, as rarely as in vanilla. Once a minute a stray cat is tried 8 to 31 blocks from a player on x and z: it appears where more than 4 beds are within 48 blocks and fewer than 5 cats. The lists name vanilla's biomes, so a biome of a data pack gets no mobs.

## Turn one mob off

Each mob has a plugin ID of its own. The change applies at the next start. A mob that is off stands still, and still appears. Shears and a brush still take from it.

```toml
[plugins]
"fallow:mobs/wolf" = false
```

The mobs are `armadillo`, `axolotl`, `bat`, `bee`, `cat`, `chicken`, `cod`, `copper_golem`, `cow`, `creeper`, `donkey`, `fox`, `glow_squid`, `goat`, `horse`, `hoglin`, `husk`, `iron_golem`, `magma_cube`, `mooshroom`, `mule`, `ocelot`, `pig`, `piglin`, `piglin_brute`, `polar_bear`, `pufferfish`, `rabbit`, `salmon`, `sheep`, `slime`, `sniffer`, `snow_golem`, `squid`, `tropical_fish`, `villager`, `wolf` and `zombie`.

## Use the behaviours in your plugin

With the feature `library` the package exports no plugin. An `Animal` is numbers and food, so you can change them. Food is item names and `#` item tags. This pig follows gold:

```rust,ignore
const GOLD_PIG: Kind = Kind::Walks(Animal {
    food: &["minecraft:gold_ingot"],
    feeds: &["minecraft:gold_ingot"],
    ..PIG
});
```

`mob_types` or `Kind::mob_type` answers `types`, `spawn_lists` answers `spawns` and `Kind::mind` gives each mob its mind. A plugin with horses or their kin passes each batch through `settle_mounts` before the minds choose, or a tamed one can have a foal with a wild one. Each takes `Foods`, what the tags of the food hold: read it with `Foods::read(|tag| ctx.item_tag(tag))`, or give `Foods::default()` when your animals name items only. A plugin with wolves also passes each batch through `call_packs` before the minds choose, or a hurt wolf calls no other. [`examples/herd`](../../examples/herd/src/lib.rs) is the whole plugin. Its pigs appear where vanilla's do, as it keeps only them in the lists.

Each `MobType` carries its `MobRules`. `BREEDING`, `GRAZING`, `shearing`, `brushing` and `laying` are the rules of vanilla, so you can change one and keep the rest. These pigs have babies that are grown after one minute:

```rust,ignore
let pig = GOLD_PIG.mob_type("pig");
let breeding = Some(Breeding { growth: 1_200, ..BREEDING });
let quick = MobType { rules: MobRules { breeding, ..pig.rules }, ..pig };
```

Monsters and guards find a player only when you pass each batch through `Sights::tell` before the minds choose, with the kind of each type and a closure that traces its rays by `host:rays/query`, as [`examples/horde`](../../examples/horde/src/lib.rs) does. The plugin then requests `host:rays/read`. Without it they go only for whoever hurts them.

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
        gives: None,
        shuns: None,
        collects: &[],
    }),
    ..ZOMBIE
});
```

A type that your plugin does not list in `types` has no rules in your world: shears take nothing from it.

`Schools` keeps the schools of fish. A plugin with cod or salmon passes each batch through `Schools::lead` before the minds choose, or no fish follows another. A pufferfish makes no sound of itself: play them from the `puff_state` and the `attack` of its answers.

An `Animal` with `digs` or `egg` needs two calls in `think`, because a mind sees no block but its ground and drops no item: `scent` tells the mobs that dig of a place before the minds choose, and `Eggs::take` takes the babies out of the answers and says where an egg drops.

A `Townsfolk` is the mind of a mob that lives by the time of day: you give it its bed, its bell, its `Activity` and what it runs from, and carry out its `door_moves`. A `Village` does all of that for the villagers of a plugin's worlds.

The module `hives` holds the rules of hives. `Hives` runs them for the plugin that calls it, `harvest` takes the honey of a full hive, and `Hive`, `bees`, `advance`, `stays_in`, `door` and `honey_after` ask the instance nothing. [`examples/apiary`](../../examples/apiary) reads a hive with them.

The module `spawners`, of the feature `spawners`, runs monster spawners for the plugin that calls it. The plugin claims their tick in its manifest, `"minecraft:spawner" = ["block-entity-tick"]`, and asks for the permissions that `Spawners` names:

```rust
#[orewyn::block_entity_tick]
fn tick(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> Result<(), Error> {
    self.spawners.tick(ctx, level, at)
}
```

[`examples/dungeon`](../../examples/dungeon) is such a plugin.

`Merchant` reads the trade in the data of any entity, `draw` gives the offers of a job and level, `Merchant::menu` makes the trade screen and `Merchant::take` counts a trade. [`examples/trading`](../../examples/trading/src/lib.rs) runs a shop with them.

## What is missing

- A pufferfish takes every player and mob to be 0.6 blocks wide and 1.8 high, stings one at a time, and does not scare at players in a peaceful world.
- An axolotl sees its targets through walls.
- A golem sees past no slab or fence.
- An axolotl hunts no drowned and no guardian, as neither has a body in Orewyn. It swims after its prey faster than in vanilla.
- Rain does not keep an axolotl wet. A restart or a reload forgets how long each was out of water and how much health it lost.
- A fox does not crouch, show its pounce or stick its face in the snow, and it does not eat what it carries. All need orewyn.
- A fox sleeps only under a block, not in any shade, wakes in rain, and picks berries only in a world with a player.
- The nearest player with something in hand counts as the one who fed a fox.
- A sniffer shows no sniffing or digging pose ([orewyn#2596](https://github.com/orewyn/orewyn/issues/2596)). A restart forgets the places that it dug at.
- A sniffer egg that two sniffers leave counts no statistic, the parents keep their hearts and the egg drops without its sound ([orewyn#2597](https://github.com/orewyn/orewyn/issues/2597)). Eggs do not hatch yet ([#235](https://github.com/orewyn/fallow/issues/235)).
- Food raises no temper of a wild horse, heals no mount and speeds no foal but golden apples and carrots. A restart or a reload of the plugin forgets the temper.
- A wild horse fed a golden apple shows hearts, and has no foal.
- A wild one does not rear, and no mount stands up on its hind legs.
- Llamas, camels, skeleton and zombie horses stand still.
- A copper golem does not open the lid of a chest, and golems do not wait for each other at one.
- Lightning takes no weathering off a copper golem, an empty hand takes nothing from it, and an axe that scrapes it takes no damage.
- Shears on a sulfur cube or a copper golem raise no `shear-entity` event, and a scooped sulfur cube counts for no advancement.
- A scooped fish, axolotl or tadpole counts for vanilla's advancements only, not for one of a data pack with `filled_bucket`.
- A golem swings no arm and an iron golem offers no poppy. Both need orewyn.
- A village is any villager: one hit angers its golems, where vanilla asks for a bad reputation. No golem keeps to a village.
- No village spawns an iron golem.
- A repair heals 24 points, not 25.
- Cats and ocelots do not hunt, sneak or leap, and a cat does not lie on beds or sit on chests. A walking player does not startle one that comes to fish.
- A stray cat counts a bed that no villager claimed, so more than 4 beds that players put down bring cats too ([#249](https://github.com/orewyn/fallow/issues/249)).
- Of the monsters, only zombies, husks, creepers, slimes, magma cubes, piglins, piglin brutes and hoglins have minds. The others appear and stand still, and villagers stand still.
- A zombie does not turn into a drowned under water, nor a husk into a zombie. There are no drowned or zombie villagers yet. They wait for orewyn ([orewyn#2749](https://github.com/orewyn/orewyn/issues/2749), [orewyn#2750](https://github.com/orewyn/orewyn/issues/2750), [orewyn#2751](https://github.com/orewyn/orewyn/issues/2751), [#286](https://github.com/orewyn/fallow/issues/286)).
- A zombie goes for no villager, golem or turtle ([#243](https://github.com/orewyn/fallow/issues/243)). Monsters are born with no armour or weapon of their own, and the difficulty changes nothing of them ([#250](https://github.com/orewyn/fallow/issues/250)).
- A creeper does not leap.
- Bees do not sting and grow no crops, and a harvest angers none, with smoke or without ([#276](https://github.com/orewyn/fallow/issues/276)).
- The plugin assumes vanilla's simulation distance of 10 chunks: the SDK does not tell it the instance's.
- An angry wolf does not look angry, and a sitting wolf that is hurt stays sitting. Both need Orewyn ([Orewyn#2111](https://github.com/orewyn/orewyn/issues/2111), [Orewyn#2291](https://github.com/orewyn/orewyn/issues/2291)).
- The anger is in the plugin's memory: a restart or a reload of the plugin calms every wolf.
- A tamed wolf learns of a fight between players from a melee swing, so an arrow does not count and a swing that another plugin cancels does.
- A tamed wolf does not fight a mob that hurts its owner, only one that its owner hits ([orewyn#2594](https://github.com/orewyn/orewyn/issues/2594)).
- Meat heals no wolf, and a wild wolf that eats meat shows hearts, though it has no pup ([orewyn#2592](https://github.com/orewyn/orewyn/issues/2592)).
- A wolf wears no wolf armour ([orewyn#2593](https://github.com/orewyn/orewyn/issues/2593)).
- After a restart or a reload, one dye is used up on a collar that already has its colour.
