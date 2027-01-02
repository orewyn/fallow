<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-commands

by Orewyn

The part `fallow-commands`: vanilla commands as plugins. Each command is a plugin of its own, `fallow:commands/<name>`, that takes the vanilla name, so a player types `/weather` as before and Orewyn's own command answers again when the plugin is off. With the feature `library` it exports no plugin; other plugins call the same behaviour, as the crate docs show.

## Commands

| Plugin | Command |
|---|---|
| `fallow:commands/attribute` | `/attribute <target> <attribute> get\|base get\|set\|reset\|modifier add\|remove\|value get` |
| `fallow:commands/advancement` | `/advancement grant\|revoke <players> only <advancement> [criterion]\|from\|through\|until <advancement>\|everything` |
| `fallow:commands/bossbar` | `/bossbar add\|remove\|list\|set\|get` |
| `fallow:commands/clear` | `/clear [players] [item] [count]` |
| `fallow:commands/clone` | `/clone [from <dimension>] <begin> <end> [to <dimension>] <destination> [strict] [replace\|masked\|filtered <filter>] [force\|move\|normal]` |
| `fallow:commands/data` | `/data get\|merge\|modify\|remove block <pos>\|entity <target>\|storage <id>` |
| `fallow:commands/damage` | `/damage <target> <amount> [type [at <pos>\|by <entity> [from <cause>]]]` |
| `fallow:commands/kill` | `/kill [targets]` |
| `fallow:commands/loot` | `/loot give <players>\|insert <pos>\|spawn <pos>\|replace block <pos> <slot> [count]\|replace entity <targets> <slot> [count]`, then `loot <table>\|kill <target>\|mine <pos> [tool\|mainhand\|offhand]\|fish <table> <pos> [tool\|mainhand\|offhand]` |
| `fallow:commands/defaultgamemode` | `/defaultgamemode <mode>`, until the instance stops |
| `fallow:commands/difficulty` | `/difficulty [peaceful\|easy\|normal\|hard]` |
| `fallow:commands/effect` | `/effect give\|clear` |
| `fallow:commands/enchant` | `/enchant <targets> <enchantment> [level]` |
| `fallow:commands/experience` | `/experience`, `/xp` `add\|set\|query`, in points or levels |
| `fallow:commands/fill` | `/fill <from> <to> <block> [mode\|replace [filter]]` |
| `fallow:commands/fillbiome` | `/fillbiome <from> <to> <biome> [replace <filter>]` |
| `fallow:commands/setblock` | `/setblock <pos> <block> [mode]` |
| `fallow:commands/forceload` | `/forceload add\|remove <from> [to]`, `/forceload remove all`, `/forceload query [at]` |
| `fallow:commands/locate` | `/locate structure\|biome\|poi <name>` |
| `fallow:commands/execute` | `/execute <steps> [run <command>]` |
| `fallow:commands/function` | `/function <name> [arguments]`, also tags and macros |
| `fallow:commands/return` | `/return <value>\|fail\|run <command>` |
| `fallow:commands/gamemode` | `/gamemode <mode> [players]` |
| `fallow:commands/give` | `/give <players> <item> [count]` |
| `fallow:commands/gamerule` | `/gamerule <rule> [value]` |
| `fallow:commands/item` | `/item replace\|fill\|override block <pos>\|entity <targets> <slot> with <item> [count]`, `/item replace\|fill\|override ... from block <pos>\|entity <sources> <slot> [modifier]`, `/item modify block <pos>\|entity <targets> <slot> <modifier>` |
| `fallow:commands/me` | `/me <action>` |
| `fallow:commands/msg` | `/msg`, `/tell`, `/w <players> <message>` |
| `fallow:commands/ride` | `/ride <target> mount <vehicle>\|dismount` |
| `fallow:commands/rotate` | `/rotate <target> <yaw> <pitch>\|facing <pos>\|facing entity <entity> [feet\|eyes]` |
| `fallow:commands/say` | `/say <message>` |
| `fallow:commands/scoreboard` | `/scoreboard objectives add\|remove\|list\|modify\|setdisplay`, `/scoreboard players list\|get\|set\|add\|remove\|reset\|enable\|operation` |
| `fallow:commands/seed` | `/seed` |
| `fallow:commands/trigger` | `/trigger <objective> [add\|set <value>]` |
| `fallow:commands/tick` | `/tick query\|rate\|freeze\|unfreeze`, `/tick step [time\|stop]`, `/tick sprint <time\|stop>` |
| `fallow:commands/time` | `/time [of <clock>] set <time\|marker>\|add <time>\|pause\|resume\|rate <rate>\|query time\|query <timeline> [repetition]`, `/time query gametime` |
| `fallow:commands/place` | `/place feature <feature> [pos]`, `/place jigsaw <pool> <target> <max_depth> [pos]`, `/place structure <structure> [pos]`, `/place template <template> [<pos> [<rotation> [<mirror> [<integrity> [<seed> [strict]]]]]]` |
| `fallow:commands/random` | `/random value\|roll <range> [sequence]`, `/random reset <sequence\|*> [seed] [includeWorldSeed] [includeSequenceId]` |
| `fallow:commands/playsound` | `/playsound <sound> [source] [players] [position] [volume] [pitch]` |
| `fallow:commands/stopsound` | `/stopsound <players> [source] [sound]` |
| `fallow:commands/team` | `/team add\|remove\|empty\|join\|leave\|list\|modify` |
| `fallow:commands/teammsg` | `/teammsg`, `/tm <message>` |
| `fallow:commands/spectate` | `/spectate [target] [player]` |
| `fallow:commands/summon` | `/summon <mob>\|lightning_bolt [pos] [data]` |
| `fallow:commands/tag` | `/tag <targets> add\|remove <name>`, `/tag <targets> list` |
| `fallow:commands/waypoint` | `/waypoint list`, `/waypoint modify <player> color <color>\|hex <hex>\|reset`, `/waypoint modify <player> style set <style>\|reset` |
| `fallow:commands/teleport` | `/teleport`, `/tp` |
| `fallow:commands/tellraw` | `/tellraw <players> <component>` |
| `fallow:commands/spreadplayers` | `/spreadplayers <center> <spreadDistance> <maxRange> [under <maxHeight>] <respectTeams> <targets>` |
| `fallow:commands/swing` | `/swing [targets] [mainhand\|offhand] [none\|whack\|stab] [duration]` |
| `fallow:commands/setworldspawn` | `/setworldspawn [position]` |
| `fallow:commands/spawnpoint` | `/spawnpoint [targets] [position] [rotation]` |
| `fallow:commands/title` | `/title <targets> clear\|reset\|title\|subtitle\|actionbar <component>\|times <fade-in> <stay> <fade-out>` |
| `fallow:commands/recipe` | `/recipe give\|take <players> <recipe\|*>` |
| `fallow:commands/dialog` | `/dialog show <players> <dialog>\|clear <players>` |
| `fallow:commands/test` | `/test run <test>\|runclosest\|resetclosest\|stop\|clearall [radius]` |
| `fallow:commands/weather` | `/weather clear\|rain\|thunder [duration]` |
| `fallow:commands/worldborder` | `/worldborder get\|add\|set\|center\|damage\|warning` |

## Permissions

Each command has a named permission, such as `fallow:command.weather.clear`, that a permission plugin allows or denies to single players. The [permissions page](../../docs/reference/permissions.md) lists them and the [guide](../../docs/guides/permissions.md) gives them. A new or renamed command goes through `cargo xtask permissions`; a name that is listed stays, with `permission = "…"` on the command if its words change.

## Run the plugin

Build with `cargo orewyn build --release` and install `fallow-commands.wasm`, or `fallow.wasm` for every part. Turn one command off with:

```toml
[plugins]
"fallow:commands/weather" = false
```

## Command blocks

`fallow:commands/command-blocks` runs the impulse, chain and repeating command blocks. An operator in creative mode sets the command on the screen of the block. A block runs when redstone powers it, or by itself while its screen says so. A chain runs in one tick, and a conditional block runs only after the block behind it succeeded. A comparator reads whether the last command succeeded, and the screen shows what it said. The game rules `command_blocks_work`, `command_block_output` and `max_command_sequence_length` hold. The command block minecart does not run yet.

The plugin reads vanilla's data for the circuits. Allow it in the instance's config, else it traps at the first signal:

```toml
[plugins."fallow:commands/command-blocks"]
raise-limits = true
```

Where this differs from vanilla:

- A command that runs as many entities counts as one success.
- A command that a command block runs speaks as `Server`, and its last output has no time before it.
- A comparator reads a new success count one tick after the command.
- A chain with more than 30 conditional blocks goes on in the next tick after each 30.
- The instance answers 64 commands of command blocks in a tick. The answers of more commands come in later ticks.
- `max_command_sequence_length` also bounds the commands of all command blocks together in one tick.
- `/data` that sets `auto` on a block does not start it.

## Place

As vanilla, `/place template` takes a structure that a structure block saved first, then one of a data pack, then one of vanilla.

`/place` reads the vanilla data and lays out structures on the tick, which takes more memory and time than a plugin gets by itself. Allow it in the instance's config, else the command traps:

```toml
[plugins."fallow:commands/place"]
raise-limits = true
```

## Attributes

What `/attribute` changes of a player is kept in their player data and given to them again when they join ([ADR-0048](../../docs/adr/ADR-0048-attribute-changes-are-kept-on-the-player.md)).

## Data

`/data` reads an entity or a storage a tick after the command, and answers then. A command also waits for the earlier ones that change what it reads, so the lines of a function see each other ([ADR-0050](../../docs/adr/ADR-0050-data-commands-wait-for-the-ones-before-them.md)). A plugin that links the library runs the same commands with `DataJobs`.

## Boss bars

A player who is on a bar sees it again after they join, and the bars are there after a restart. They are kept on the world `orewyn:world`. If your default world has another name, or you want another world, name it in `plugins/fallow.commands.bossbar/config.toml`:

```toml
world = "example:lobby"
```

The world must be an Anvil world that is not read-only, else the bars go when the instance stops ([ADR-0025](../../docs/adr/ADR-0025-boss-bars-are-kept-on-a-world-named-by-a-setting.md)).

A plugin that links the library keeps bars of its own with `BossBarStore::new("acme:plugin/bars")`. It cannot change the bars of the command.

## Scoreboard

The objectives and scores are those of the instance, so `@a[scores={kills=1..}]` selects by them and they are there after a restart. A criterion is `dummy`, `trigger`, `deathCount`, `health` or a statistic such as `minecraft.mined:minecraft.stone`. The plugin counts them, so they stand still while it is off.

The instance does not count criteria, so the plugin keeps what each objective counts on the world `orewyn:world` ([ADR-0040](../../docs/adr/ADR-0040-the-world-keeps-what-an-objective-counts.md)). If your default world has another name, name it in `plugins/fallow.commands.scoreboard/config.toml`:

```toml
world = "example:lobby"
```

The world must be an Anvil world that is not read-only, else the criteria go when the instance stops.

## Random sequences

A named sequence draws the numbers of vanilla and goes on after a restart. The sequences are kept on the world `orewyn:world`, and a new one takes the seed of that world. If your default world has another name, or you want another world, name it in `plugins/fallow.commands.random/config.toml`:

```toml
world = "example:lobby"
```

The world must be an Anvil world that is not read-only, else the sequences go when the instance stops ([ADR-0027](../../docs/adr/ADR-0027-random-sequences-are-kept-on-a-world-named-by-a-setting.md)).

A plugin that links the library keeps sequences of its own with `Sequences::load` and `Sequences::save` under its own key.

## Teams

The teams are those of the instance, so `@a[team=red]` selects their members and members without friendly fire cannot hurt each other. The plugin keeps no second board. It remembers only what it last wrote: commands of one function see each other, and a change keeps the colours and styles of the team's other texts, also of a team that another plugin styled.

## Differences

- `/attribute` knows `max_health`, `movement_speed`, `sneaking_speed`, `movement_efficiency`, `water_movement_efficiency`, `jump_strength`, `gravity` and `step_height`, and its value holds the base and the modifiers that plugins and commands added, not those of items and effects.
- `/attribute` changes only `max_health`, `jump_strength` and `step_height` of a mob, the change of a mob lasts until it unloads, and the reset of a mob does not name the default.
- `/attribute` holds a base value within the range of the attribute. A player with more than 20 maximum health joins with at most 20 health.
- A read of `/attribute` sees a change from the next tick.
- `/advancement` names one advancement by the title of vanilla's data, which the console shows as its translation key. Its refusals, and every message about one of a data pack or a plugin or one without a title, name it by its ID.

- `/data` answers a tick later for an entity, a storage and a source of them. `execute store` and `return run` then read nothing from it, except for the console and RCON, and other operators are not told of the change.
- `/data` names a mob by its type, and does not reach a placed armour stand, a minecart or a boat as [Orewyn says](https://github.com/orewyn/orewyn/blob/main/docs/guides/sdk/data.md#nbt-of-entities-players-and-storage).
- `/data modify ... append`, `prepend` and `insert` on an entity or a storage write the whole first key of the path back, so another plugin that changes it in the same tick is overwritten.
- `/data get` shows at most 256 KiB of NBT.
- `/random` keeps at most 32 KiB of sequences, a few hundred of them.
- `/random reset` takes its arguments as free text, so the client does not complete them.
- Loot tables of Orewyn do not draw from these sequences.
- Numbers from no sequence come from the seed and the game time of a world, so someone who knows both can predict them.
- `/random roll` by anything but a player says `Server`, and the console does not hear the roll of a player.
- `/damage` answers before the hit lands, so it says "Applied" also when something else stops it: a game rule, a hit just before, or a target without health. It does not hurt an item or another thing without health.

- `/damage` hits with at most 1024, more than any health. It knows the damage types of vanilla, not those of a data pack.

- `/kill` and `/damage` name a mob by its type.

- `/bossbar` does not suggest the IDs of the bars. The bars of an instance are limited to 32 KiB together, about 1,500 places for players on bars.
- `/spreadplayers` knows the heights of vanilla's dimensions only; another dimension counts as the overworld. It waits a few ticks for a chunk that is not loaded, which it generates, for a wide area, of which one tick reads 256 columns, or for the rotation of an entity that is no player; `execute` and functions do not see its result then. After 90 ticks it gives up with vanilla's "Could not spread" message.

- `/teleport` moves players only ([Orewyn#1722](https://github.com/orewyn/orewyn/issues/1722)); a player moved to a player keeps their look.

- `/setblock` and `/fill` take no block data, and the `replace` filter of `/fill` is one block, not a tag or a state.

- `/fillbiome` changes at most 32768 biomes in one command, also when `max_block_modifications` is higher. Its `#` filter follows the biome tags of the data packs. A position outside the world answers "That position is not loaded".

- `/ride` takes a player or an entity as the rider and as the vehicle. A selector does not find a minecart, boat or armor stand ([orewyn#2734](https://github.com/orewyn/orewyn/issues/2734)), but `dismount` takes a rider off a boat. It seats no spectator. It does not see that a player sits in a minecart ([orewyn#2753](https://github.com/orewyn/orewyn/issues/2753)).

- `/ride` takes a player or an entity as the rider and as the vehicle. A selector does not find a minecart, boat or armor stand ([orewyn#2734](https://github.com/orewyn/orewyn/issues/2734)), but `dismount` takes a rider off a boat. It seats no spectator. It does not see that a player sits in a minecart ([orewyn#2753](https://github.com/orewyn/orewyn/issues/2753)).

- `/rotate ... eyes` aims at the eyes of a standing player; any other entity it looks at by its feet ([Orewyn#2102](https://github.com/orewyn/orewyn/issues/2102)). The source's anchor is its feet, also after `execute anchored eyes`.

- `/clone` takes the IDs of Orewyn's worlds after `from` and `to`, so `minecraft:the_nether` names a world called `the_nether`, not every Nether.
- `/clone` writes a large box over several ticks, and a reload or a trap during them leaves the box half written. The block ticks that it copies count from the tick that writes them, so those of such a box act as much later. The client does not complete the words after the destination, a property that the `filtered` block has not takes nothing instead of an error, and a position outside the world answers "That position is not loaded".

- `/item` takes a slot name of vanilla, not a slot source of a data pack, and the ID of an item modifier, not one written out.
- `/item` reaches the hotbar, inventory, hands and armor of a player, the hands and armor of a mob or armor stand, and the slots of a container block. It says that the target does not have the others: the ender chest, cursor and crafting grid, `armor.body`, `saddle`, the inventory of a villager or horse, and the slots of an item frame or a minecart ([Orewyn#2425](https://github.com/orewyn/orewyn/issues/2425)).
- `/item` reads the items of a mob a tick later, so the answer of a command that copies from a mob or changes one with `modify` goes to the player who typed it, and to the log instead of the console or RCON ([Orewyn#2426](https://github.com/orewyn/orewyn/issues/2426)).

- `/loot loot` and `/loot fish` take the ID of a table, not one written out, and the client does not complete the tool of `mine` and `fish`.
- `/loot` does not know whether a mob burns, so a burning one drops raw meat. It reads a sheep, slime or magma cube a tick later, so the answer of `/loot ... kill` for one of them goes to the player who typed it, and to the log instead of the console or RCON ([Orewyn#2426](https://github.com/orewyn/orewyn/issues/2426)). The same holds for `mainhand` and `offhand` of a mob.
- `/loot ... mine` leaves out what a block entity holds, such as the contents of a shulker box.
- `/loot` names a mob or block in its errors by its ID, and drops at the feet what a player given loot has no room for.

- `/scoreboard` has no `playerKillCount`, `totalKillCount`, `food`, `air`, `armor`, `xp`, `level`, `teamkill` or `killedByTeam` criteria.
- `/scoreboard` has no `numberformat`, `displayautoupdate` or `players display`: the instance has no call for them ([Orewyn#2574](https://github.com/orewyn/orewyn/issues/2574)).
- An objective that a vanilla world brought does not count until it is added again.
- A holder of `/scoreboard players` that is a selector has no spaces. With a selector other than `@s` and `@a`, the other operators do not hear of the command, and `execute store` and functions do not get its number ([Orewyn#2575](https://github.com/orewyn/orewyn/issues/2575)).
- `/scoreboard` does not suggest objectives or holders. `/trigger` suggests the triggers that you can use.
- `/scoreboard` reads scores as the last tick left them, plus what the same command plugin wrote in this tick. A `/trigger` in the same tick is not seen.

- `/msg` reaches players of this instance only.

- `/place` puts into a copy of the chunks that holds plains as its biome, and places no feature or jigsaw pool of a data pack.
- `/place structure` lays a structure out on the terrain of the default preset, also in a world with another one.
- `/place` sets blocks without telling their neighbours, and a large placement takes several ticks.

- The instance does not save teams, so they are gone after it stops ([Orewyn#2389](https://github.com/orewyn/orewyn/issues/2389)).
- `/team join` and `/team leave` take players who are online and entities, not other names.
- `/team modify` has no `deathMessageVisibility`, and the client does not complete its options and values ([Orewyn#2397](https://github.com/orewyn/orewyn/issues/2397)).
- `/team list` and `/team empty` see a `join` or `leave` only from the next tick.

- `/swing` swings also an entity that is in the first half of a swing, which vanilla leaves as it is. Without an animation, it swings as a hit does for 6 ticks.

- `/time` knows the clocks `minecraft:overworld` and `minecraft:the_end`, not those of a data pack ([Orewyn#4129](https://github.com/orewyn/orewyn/issues/4129)). `of <clock>` finds its clock through the sender's world, the default world or the world named as its dimension. The client does not complete clocks, markers and timelines. A change of a clock is read from the next tick, so two `add` in one function count once.

- `/tick query` has no percentiles of the tick time.

- The report of `/tick sprint` takes the time of a tick from the average of the last 100 ticks, so a short sprint also counts ticks from before it. The report goes to the log and to the player who started the sprint, not to other operators.

- A `/tick` command sees the changes of another one only from the next tick, so two in one function do not see each other.

- `/playsound` has no `min-volume`, and does not say when a player is too far to hear.

- `/summon` makes mobs and lightning only, and a skeleton horse that is summoned as a trap gets no tags.
- `/locate` answers a few ticks later, so `execute store` and functions do not get what it found. It does not say the ID of the structure that it found for a tag.
- `/test` runs one test at a time, named in full. `/test clearall` clears at most 63 tests at once, so run it again for more.
- `/execute` has `as`, `at`, `positioned`, `rotated`, `facing`, `align`, `anchored`, `in`, `if`/`unless` `entity`, `block`, `blocks`, `dimension`, `loaded`, `biome` and `function`, and `run`. `store`, `on` and `summon` are not in it. `in` finds a world only if it is the sender's, the default one or named as its dimension. A mistake in the command after `run` is told once for each source, when it runs.
- `/spectate` takes any entity that a selector finds, and says nothing more when the player cannot see it.
- `/waypoint list` also names a player who is hidden from you.

- `/give` takes an item without components.
- Taking points or levels with `/experience` leaves the total of points, which the death screen shows as the score, as it was ([Orewyn#2099](https://github.com/orewyn/orewyn/issues/2099)).

- `/experience` reads the bar as the last tick left it, so of two changes of levels or two takes in the same tick only the last counts ([Orewyn#2099](https://github.com/orewyn/orewyn/issues/2099)).

- `/enchant` knows the enchantments and levels of vanilla's data, not those of a data pack. The items that an enchantment supports and its exclusive set follow the item and enchantment tags of the data packs. It names an item without a custom name and a mob by their IDs, and the console reads the translation key of an enchantment. As `/item`, it reads what a mob holds a tick later, so its answer then goes to the player who typed it, and to the log instead of the console or RCON ([Orewyn#2426](https://github.com/orewyn/orewyn/issues/2426)).

- `/effect` and `/gamemode` act on players only, not on mobs ([Orewyn#1722](https://github.com/orewyn/orewyn/issues/1722)).
