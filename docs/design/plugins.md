# The plugins and libraries

An admin installs `fallow` for all of vanilla survival, or the parts that a world needs. A plugin author who wants one vanilla feature links the rules of its part. A part does one thing, so its name says what is in it.

## Parts

| Plugin | ID | Holds | Needs |
|---|---|---|---|
| `fallow` | all of the below but `fallow-admin` | Every other part in one package | |
| `fallow-world-gen` | `fallow:world-gen`, the generator of the overworld, the Nether and the End | Terrain, caves, biomes, ores, trees, structures | |
| `fallow-mobs` | `fallow:mobs`, `fallow:mobs/<name>` for each mob, and `fallow:mobs/spawners` | Goals and brains, spawn lists, spawners, breeding, taming, villagers and trade, hives, raids, the dragon fight | |
| `fallow-growth` | `fallow:growth` | Crops, trees, grass, vines, picking berries and shearing plant tips, chorus, dripstone and amethyst growing, coral dying, trampled farmland, eyeblossoms, dried ghasts, drips into cauldrons, eggs hatching, leaf decay, bone meal | `fallow-world-gen` |
| `fallow-fire` | `fallow:fire` | Fire spreading and burning blocks away, lava setting things alight, burning bodies melting powder snow | `fallow-world-gen` |
| `fallow-copper` | `fallow:copper` | Copper ageing, waxing, scraping, lightning cleaning, golem statues | |
| `fallow-redstone` | `fallow:redstone` | Circuits, pistons, observers, tripwire, daylight detectors, redstone ore, hoppers, dispensers, rails, minecarts | `fallow-world-gen` |
| `fallow-crafting` | `fallow:crafting` | The vanilla recipes, furnaces, campfires, brewing, enchanting, anvils, smithing, grindstones, looms, cartography tables, beacons, conduits | |
| `fallow-advancements` | `fallow:advancements` | The vanilla advancements and their rewards | |
| `fallow-statistics` | `fallow:statistics` | Counting what vanilla counts | |
| `fallow-hunger` | `fallow:hunger` | Hunger, what food gives, healing by food, starving | |
| `fallow-totem` | `fallow:totem` | The totem of undying of players and mobs | |
| `fallow-equipment` | `fallow:equipment` | What worn gear gives: the Water Breathing of the turtle helmet | |
| `fallow-daylight` | `fallow:daylight` | The day cycle, weather that changes by itself, beds, skipping the night, respawn anchors | |
| `fallow-block-uses` | `fallow:block-uses` | What a click on a block does: cauldrons, flower pots, cakes, pumpkins, composters, the dragon egg, mud and tools on blocks | |
| `fallow-operator-tools` | `fallow:operator-tools` | The debug stick, and the click that raises a light block | |
| `fallow-portals` | `fallow:portals` | Lighting and building portals, finding the partner, end gateways, eyes of ender | |
| `fallow-loot` | `fallow:loot` | The loot of structure chests | |
| `fallow-fishing` | `fallow:fishing` | Bites and catches | |
| `fallow-maps` | `fallow:maps` | Maps that draw the land, treasure and explorer maps | |
| `fallow-recipe-book` | `fallow:recipe-book` | Unlocking recipes, knowledge books | |
| `fallow-trials` | `fallow:trials` | Trial spawners, vaults, ominous events | |
| `fallow-commands` | `fallow:commands`, and `fallow:commands/<name>` for each command | The vanilla commands that change a game, functions, command blocks | `fallow-world-gen`, `fallow-redstone` |
| `fallow-admin` | `fallow:commands/<name>` for each command | The vanilla commands that operate the instance: who may join, who is an operator. A package of its own, not in `fallow` | |

`fallow-growth` and `fallow-fire` link the block states, the tree features and the view of a running world of `fallow-world-gen`, not its plugin, so each still runs alone. `fallow-redstone` links its data files in the same way. `fallow-commands` links what `/place` places: the features, structure templates, jigsaw pools and structures. Where vanilla joins two of them, such as a hopper that empties a furnace or a mob that a structure asks for, they meet through the core: containers, block states, structure data and events. For command blocks it links the circuits of `fallow-redstone`, to know whether a block has a signal ([ADR-0229](../adr/ADR-0229-command-blocks-read-power-with-the-redstone-rules.md)). `/locate` asks the core for a structure and does not know who generated it. A part that must call another gets a row in "Needs", and the call is optional, so each part still runs alone.

[`fallow-advancements`](../../plugins/fallow-advancements) adds vanilla's advancements under their vanilla names, which Orewyn has none of; Orewyn awards them and gives their rewards. [`examples/story`](../../examples/story) adds one tab with its library.

[`fallow-statistics`](../../plugins/fallow-statistics) does vanilla's counting; it counts from the events that tell what a player did ([ADR-0561](../adr/ADR-0561-statistics-count-from-what-orewyn-tells.md)).

[`fallow-hunger`](../../plugins/fallow-hunger) runs hunger; Orewyn keeps the eating ([ADR-0009](../adr/ADR-0009-hunger-keeps-what-orewyn-does-not.md)). The plugin claims the foods with an effect and gives, takes or clears it itself ([ADR-0618](../adr/ADR-0618-the-hunger-plugin-gives-the-effects-of-food.md)). It also teleports whoever eats a chorus fruit ([ADR-0617](../adr/ADR-0617-a-chorus-fruit-is-heard-once-the-teleport-happened.md)); [`examples/anchor`](../../examples/anchor) is another author's plugin that stops it.

[`fallow-totem`](../../plugins/fallow-totem) saves players and mobs that hold a totem of undying. Orewyn has no totem of its own, so it needs no `[plugins]` key ([ADR-0621](../adr/ADR-0621-the-totem-is-a-part-of-its-own.md)).

[`fallow-equipment`](../../plugins/fallow-equipment) gives what worn gear gives, such as the Water Breathing of the turtle helmet; Orewyn keeps the protection ([ADR-0616](../adr/ADR-0616-worn-gear-is-a-part-of-its-own.md)).

[`fallow-copper`](../../plugins/fallow-copper) ages copper, waxes it from a dispenser, cleans it under lightning and poses and wakes copper golem statues by claiming their hooks, and waxes and scrapes by hand through `orewyn:player/use-item-on-block`, with no `[plugins]` key ([ADR-0661](../adr/ADR-0661-copper-changes-in-the-tick-after-the-click.md)).

[`fallow-growth`](../../plugins/fallow-growth) runs vanilla's growth by claiming the blocks, which replaces Orewyn's rules for those hooks with no `[plugins]` key; its README lists what Orewyn still does. It picks berries by claiming the click, and stops a tip with shears through `orewyn:player/use-item-on-block` ([ADR-0869](../adr/ADR-0869-shears-cut-plant-tips-after-the-blocks-own-use.md)). [`examples/greenhouse`](../../examples/greenhouse) is a plugin of another author made from its library.

[`fallow-fire`](../../plugins/fallow-fire) spreads fire and lights it from lava by claiming their ticks, with no `[plugins]` key; its README lists what Orewyn still does. [`examples/sparks`](../../examples/sparks) is a plugin of another author made from its library.

What a projectile does to the block that it hits belongs to the part that holds the block, through the claim `projectile-hit`: `fallow-fire` lights TNT and candles, `fallow-growth` breaks chorus flowers, dripstone and sulfur spikes and chimes amethyst, and `fallow-mobs` rings bells.

[`fallow-mobs`](../../plugins/fallow-mobs) runs the minds of the animals, axolotls, sniffers among them, horses and their kin among them, bats, bees, fish, squid, zombies, husks, creepers, slimes, magma cubes and copper golems for each world with `mobs = "fallow:mobs"`, without which mobs stand still, and each `fallow:mobs/<name>` turns one on ([ADR-0023](../adr/ADR-0023-each-mob-is-switched-by-a-plugin-of-its-own.md)); the plugin also lists which animals and monsters appear where, in place of the lists of the vanilla data ([ADR-0024](../adr/ADR-0024-the-spawn-lists-are-tables-of-the-part.md)). A villager lives by the time of day: the plugin gives its mind its bed, its bell and the hour, claims them as points of interest, and opens its doors, as the mind itself sees only what orewyn tells a mind. The other monsters stand still, and Orewyn keeps the spawn cycle, its caps and despawning. `fallow:mobs/spawners` runs the monster spawners in place of Orewyn's ([ADR-0564](../adr/ADR-0564-a-plugin-of-its-own-claims-the-spawners.md)), and [`examples/dungeon`](../../examples/dungeon) takes them alone. The monsters choose whom they go for in their minds ([ADR-0042](../adr/ADR-0042-the-monsters-choose-their-targets-in-their-minds.md)); [`examples/horde`](../../examples/horde) makes its own zombies. `fallow:mobs/villager` runs the villager trade, which Orewyn does not have ([ADR-0038](../adr/ADR-0038-the-villager-plugin-runs-the-trade.md)); Each trade raises `villager_trade`, so the advancements of vanilla and of data packs see it. [`examples/trading`](../../examples/trading) links its rules. The plugin runs beehives and bee nests, as Orewyn runs no hive ([ADR-0686](../adr/ADR-0686-fallow-mobs-runs-the-hives-with-no-setting.md)); [`examples/apiary`](../../examples/apiary) reads a hive with its rules. The plugin also builds the snow, iron and copper golems by claiming `build` of their heads, whatever runs the mobs of the world. The plugin also gives the rules of breeding, taming, shearing, grazing and laying, and Orewyn keeps the bodies that they change ([ADR-0037](../adr/ADR-0037-the-rules-of-bodies-are-data-of-the-mob-types.md)). A bogged and a snow golem have a shearing rule and no mind. Orewyn picks no target for these mobs, so the minds do: whoever hurt them, and for a polar bear a player near its cub and a fox. A fox pounces on chickens and rabbits, carries what it finds, eats the berries of a bush, sleeps by day under a roof and runs from players who do not sneak; the plugin keeps whom it trusts ([ADR-0045](../adr/ADR-0045-the-plugin-keeps-whom-a-fox-trusts.md)). A copper golem's mind only walks: which chest it goes to, what it carries and how it weathers need the instance, so the plugin does that for the whole batch before the minds choose. A mind sees one mob and no bed, so a cat's gift in the morning is chosen for the whole batch from `orewyn:player/wake`, and dropped by the laying rule of its type. An axolotl's mind and the plugin share notes: the mind says whether it is in water, and the plugin, which hears of damage and deaths, says when it plays dead and hurts the one that dries out ([ADR-0043](../adr/ADR-0043-a-mind-and-its-plugin-share-notes.md)). A mind sees its own mob only, so the schools of fish are kept by a pass over each batch before the minds choose, as the calls of a wolf pack are. A mount's mind wraps that of an animal, and the plugin takes the love of wild and ridden mounts out of each batch ([ADR-0041](../adr/ADR-0041-a-mount-is-an-animal-with-a-mind-around-it.md)). [`fallow-mobs`](../../plugins/fallow-mobs) runs the minds of the animals, bats, bees, fish, squid, zombies, creepers, slimes, magma cubes and golems for each world with `mobs = "fallow:mobs"`, in place of `vanilla:mobs`, and each `fallow:mobs/<name>` turns one on ([ADR-0023](../adr/ADR-0023-each-mob-is-switched-by-a-plugin-of-its-own.md)); the plugin also lists which animals and monsters appear where, in place of the lists of the vanilla data ([ADR-0024](../adr/ADR-0024-the-spawn-lists-are-tables-of-the-part.md)). A bogged has a shearing rule and no mind. The golems have a sentry mind, and the plugin repairs them, offends them by a hit villager and melts or snows a snow golem ([ADR-0049](../adr/ADR-0049-the-golems-have-a-sentry-mind-and-errands-in-the-plugin.md)). orewyn picks no target for these mobs, so the minds do: whoever hurt them, and for a polar bear a player near its cub and a fox.

[`fallow-loot`](../../plugins/fallow-loot) fills the containers of structures by claiming their loot, with no `[plugins]` key, so Orewyn asks it before one is first used ([ADR-0560](../adr/ADR-0560-the-loot-plugin-claims-the-containers.md)); Orewyn keeps the loot engine and the drops of broken blocks. [`examples/loot`](../../examples/loot) fills a chest with its library.

[`fallow-redstone`](../../plugins/fallow-redstone) runs circuits by claiming the hooks of the blocks that react to a signal; its README lists what Orewyn still does.

[`fallow-block-uses`](../../plugins/fallow-block-uses) fills and washes in cauldrons, fills flower pots, eats cakes, carves pumpkins, fills composters by hand and hopper, makes mud with water bottles and moves the dragon egg by claiming their clicks and cancelling the punch at the egg, and strips, tills, flattens and douses by taking the use of an axe, hoe or shovel, with no `[plugins]` key; Orewyn keeps decorated pots, the fall of the egg and the hopper that takes bone meal out of a composter. [`examples/restless-gold`](../../examples/restless-gold) is made from its library.

[`fallow-operator-tools`](../../plugins/fallow-operator-tools) runs the debug stick and the click on a light block by taking those clicks, which replaces Orewyn's own with no `[plugins]` key.

[`fallow-portals`](../../plugins/fallow-portals) lights and keeps portals by claiming their blocks, with no `[plugins]` key, takes players through portals, where it finds or builds the partner portal ([ADR-0562](../adr/ADR-0562-the-portals-plugin-runs-travel.md)), throws eyes of ender towards the nearest stronghold ([ADR-0031](../adr/ADR-0031-a-thrown-eye-is-an-entity-of-the-plugin.md)) and gives a new end gateway its exit ([ADR-0030](../adr/ADR-0030-the-exit-of-a-gateway-is-found-over-ticks.md)); Orewyn counts the time in a portal and names the linked world. [`examples/explorer`](../../examples/explorer) rewards a thrown eye and [`examples/twin-worlds`](../../examples/twin-worlds) links worlds.

[`fallow-daylight`](../../plugins/fallow-daylight) runs the day and the weather, and beds, respawn anchors and the skipped night, each unless its config switches it off, which Orewyn does none of; Orewyn keeps the respawn, and `fallow:mobs` spawns the phantoms. [`examples/daylight`](../../examples/daylight) links its day without its plugin.

[`fallow-commands`](../../plugins/fallow-commands) takes a vanilla command name with one plugin for each command; Orewyn's command answers again when that plugin is off. It has `/attribute`, `/advancement`, `/bossbar`, `/clear`, `/clone`, `/damage`, `/data`, `/defaultgamemode`, `/dialog`, `/difficulty`, `/effect`, `/enchant`, `/execute`, `/experience` (also `/xp`), `/fill`, `/fillbiome`, `/forceload`, `/function`, `/gamemode`, `/gamerule`, `/give`, `/item`, `/kill`, `/locate`, `/loot`, `/me`, `/msg`, `/place`, `/playsound`, `/random`, `/recipe`, `/return`, `/ride`, `/rotate`, `/say`, `/scoreboard`, `/seed`, `/setblock`, `/time`, `/setworldspawn`, `/spawnpoint`, `/spectate`, `/spreadplayers`, `/stopsound`, `/summon`, `/swing`, `/tag`, `/team`, `/teammsg` (also `/tm`), `/teleport`, `/tellraw`, `/test`, `/tick`, `/title`, `/trigger`, `/waypoint`, `/weather` and `/worldborder` so far. `/place template` also places what a structure block saved; [`examples/structure-block`](../../examples/structure-block) puts one down. `fallow:commands/command-blocks` runs the command blocks.

[`fallow-crafting`](../../plugins/fallow-crafting) runs every station of its row: furnaces, campfires, brewing stands, enchanting tables, smithing tables, anvils, grindstones, looms, cartography tables, beacons and conduits. It turns on vanilla's grid and stonecutter recipes, which Orewyn reads and matches. Other plugins link its rules as a library ([README](../../plugins/fallow-crafting/README.md#use-the-library)).

[`fallow-trials`](../../plugins/fallow-trials) runs trial spawners and vaults, which Orewyn does not run, so no `[plugins]` key is needed. It claims the tick and the use of `minecraft:vault`, and finds trial spawners in the chunks around players and keeps their state in vanilla's keys of the block entity; its README lists what differs from vanilla.

[`fallow-recipe-book`](../../plugins/fallow-recipe-book) unlocks a recipe that a player used and what a vanilla advancement rewards, and runs the knowledge book, which Orewyn does none of; Orewyn keeps the book, its screen and `limited_crafting`. [`examples/starter-recipes`](../../examples/starter-recipes) gives a new player recipes with its library.

[`fallow-fishing`](../../plugins/fallow-fishing) holds its rules. Its plugin brings the fish that bite and runs on a timer while a line is out ([ADR-0021](../adr/ADR-0021-fishing-takes-the-place-of-orewyns.md)).

[`fallow-maps`](../../plugins/fallow-maps) gives a player a new map for a used empty map, which Orewyn does not do. The land on it is not drawn yet ([#317](https://github.com/orewyn/fallow/issues/317)).

## Parts to come

A part gets its package and its row above in the change that brings its first rules. Until then it costs no file and `fallow` has no ID for it ([ADR-0055](../adr/ADR-0055-the-manifest-of-every-part-is-generated.md)).

| ID | Will hold | Needs |
|---|---|---|
| `fallow:sculk` | Spreading sculk, sensors, shriekers | |
| `fallow:archaeology` | Brushing suspicious sand and gravel | |

## Keys

- Everything that a Fallow plugin registers has the namespace `fallow`: plugin IDs, generators, commands, permissions, components, stored data, events, contracts, metrics and config tables. None is `vanilla:`.
- A key that the game itself defines keeps `minecraft:`, because the client, saved worlds, data packs and commands know it by that name: blocks, items, entity types, biomes, dimensions, structures, loot tables, recipes, advancements, statistics, game rules. Fallow provides what is behind such a key and does not rename it.
- A player types a command by its vanilla name, `/give`. Its plugin ID is `fallow:commands/give`.

## One package for each part

| Folder | Package | Holds |
|---|---|---|
| `plugins/fallow-mobs` | `fallow-mobs` | The part: a manifest, `src/plugin.rs` with the handlers, and the rules beside it |
| `plugins/fallow` | `fallow` | One package with every plugin ID but those of `fallow-admin` |
| `crates/<name>` | | Code that two or more plugins share |

## The generator

A world names the generator by the plugin ID:

```toml
[worlds."orewyn:world"]
generator = "fallow:world-gen"
spawn = [0.5, 80.0, 0.5]
```

One plugin fills all three dimensions, because an instance takes one plugin that provides `orewyn:world-gen/api`. The dimension type of a world says which one it is. [`examples/mushroom-world`](../../examples/mushroom-world) is a generator of another author made from the library. The plugin follows the world's `structures` setting and preset (`large_biomes`, `amplified`, `single_biome_surface` and flat change the overworld only), finds the spawn point, answers `/locate` and `/place structure` (another plugin places features and structures with the library, as [`examples/grove`](../../examples/grove) does), and blends new terrain with the chunks of an older version. The plugin asks for 512 MiB, so set `raise-limits = true` for it. It makes a chunk in three steps, `carvers`, `features` and `full`: decoration writes into the chunks around, in the order in which chunks are asked for and up to 2 by 2 chunks in one call ([ADR-0032](../adr/ADR-0032-served-chunks-are-decorated-in-the-order-they-are-asked-for.md)).

Each generation thread runs its own copy of the plugin, and the copies repeat no work: with more threads a chunk costs about the same CPU time. So leave `tick.generation-threads` at its default, and set fewer only to save memory or to leave cores free. Pregenerating 1,024 chunks on 4 vCPU (seed 1, `vanilla:anvil`, `vanilla:lighting`):

| `tick.generation-threads` | Wall time | CPU time | Peak memory of the instance |
|---|---|---|---|
| 4 (default) | 5 s | 16 s | 382 MiB |
| 1 | 15 s | 15 s | 257 MiB |

The package `fallow` compiles the `plugin.rs` of each part but `fallow-admin`, so no handler is written twice ([ADR-0012](../adr/ADR-0012-one-package-for-each-part.md)). Its `orewyn.toml` is generated from the parts' manifests, in the order of the parts table: change a part's `orewyn.toml`, then run `cargo xtask manifest`. `cargo xtask check` refuses a manifest that is out of date. [`examples/fishing`](../../examples/fishing) is a plugin that links the rules of one part without its plugin.

- The tables of the package `fallow` request the permissions of every part, because one component holds the imports of all of them.
- A part whose rules others link has the feature `library`, which leaves its plugin out. A package can export its plugin once, so a plugin that links the rules takes that feature.
- The rules take what differs as a parameter and name no plugin. The behaviours of mobs name no mob: "follow the player who holds food" is one function for a cow and for the pet of a minigame.
- `src/plugin.rs` holds no rule. If a plugin author would have to copy something out of it, it belongs in the rules.
- `fallow` and a single part cannot be installed together: they have the same IDs, and the instance refuses the second.

## How a part arrives

1. Orewyn has the capabilities that the part needs, in the public SDK.
2. The code moves here from Orewyn with its recorded vanilla cases, in the part's `tests/vanilla/` ([recordings](../guides/recordings.md)).
3. The part passes the cases that Orewyn passed.
4. Orewyn drops its copy.

Until step 4 a server runs one of the two, never both. The order is in the [milestones](https://github.com/orewyn/fallow/milestones). Growth goes first of the parts that change blocks, because it is small. Every part is WebAssembly, and world generation moves before it is made faster ([ADR-0004](../adr/ADR-0004-every-part-runs-as-webassembly.md)).
