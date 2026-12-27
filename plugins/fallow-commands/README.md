<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-commands

by orewyn

The part `fallow-commands`: vanilla commands as plugins. Each command is a plugin of its own, `fallow:commands/<name>`, that takes the vanilla name, so a player types `/weather` as before and orewyn's own command answers again when the plugin is off. With the feature `library` it exports no plugin; other plugins call the same behaviour, as the crate docs show.

## Commands

| Plugin | Command |
|---|---|
| `fallow:commands/clear` | `/clear [players] [item] [count]` |
| `fallow:commands/clone` | `/clone [from <dimension>] <begin> <end> [to <dimension>] <destination> [strict] [replace\|masked\|filtered <filter>] [force\|move\|normal]` |
| `fallow:commands/damage` | `/damage <target> <amount> [type [at <pos>\|by <entity> [from <cause>]]]` |
| `fallow:commands/kill` | `/kill [targets]` |
| `fallow:commands/defaultgamemode` | `/defaultgamemode <mode>`, until the instance stops |
| `fallow:commands/difficulty` | `/difficulty [peaceful\|easy\|normal\|hard]` |
| `fallow:commands/effect` | `/effect give\|clear` |
| `fallow:commands/fill` | `/fill <from> <to> <block> [mode\|replace [filter]]` |
| `fallow:commands/setblock` | `/setblock <pos> <block> [mode]` |
| `fallow:commands/gamemode` | `/gamemode <mode> [players]` |
| `fallow:commands/give` | `/give <players> <item> [count]` |
| `fallow:commands/gamerule` | `/gamerule <rule> [value]` |
| `fallow:commands/me` | `/me <action>` |
| `fallow:commands/msg` | `/msg`, `/tell`, `/w <players> <message>` |
| `fallow:commands/say` | `/say <message>` |
| `fallow:commands/seed` | `/seed` |
| `fallow:commands/time` | `/time set\|add\|query` |
| `fallow:commands/random` | `/random value\|roll <range> [sequence]`, `/random reset <sequence\|*> [seed] [includeWorldSeed] [includeSequenceId]` |
| `fallow:commands/playsound` | `/playsound <sound> [source] [players] [position] [volume] [pitch]` |
| `fallow:commands/stopsound` | `/stopsound <players> [source] [sound]` |
| `fallow:commands/teleport` | `/teleport`, `/tp` |
| `fallow:commands/tellraw` | `/tellraw <players> <component>` |
| `fallow:commands/setworldspawn` | `/setworldspawn [position]` |
| `fallow:commands/weather` | `/weather clear\|rain\|thunder [duration]` |
| `fallow:commands/worldborder` | `/worldborder get\|add\|set\|center\|damage\|warning` |

## Run the plugin

Build with `cargo orewyn build --release` and install `fallow-commands.wasm`, or `fallow.wasm` for every part. Turn one command off with:

```toml
[plugins]
"fallow:commands/weather" = false
```

## Random sequences

A named sequence draws the numbers of vanilla and goes on after a restart. The sequences are kept on the world `orewyn:world`, and a new one takes the seed of that world. If your default world has another name, or you want another world, name it in `plugins/fallow.commands.random/config.toml`:

```toml
world = "example:lobby"
```

The world must be an Anvil world that is not read-only, else the sequences go when the instance stops ([ADR-0025](../../docs/adr/ADR-0025-random-sequences-are-kept-on-a-world-named-by-a-setting.md)).

A plugin that links the library keeps sequences of its own with `Sequences::load` and `Sequences::save` under its own key.

## Differences

- `/random` keeps at most 32 KiB of sequences, a few hundred of them.
- `/random reset` takes its arguments as free text, so the client does not complete them.
- Loot tables of orewyn do not draw from these sequences.
- Numbers from no sequence come from the seed and the game time of a world, so someone who knows both can predict them.
- `/random roll` by anything but a player says `Server`, and the console does not hear the roll of a player.
- `/damage` answers before the hit lands, so it says "Applied" also when something else stops it: a game rule, a hit just before, or a target without health. It does not hurt an item or another thing without health.

- `/damage` hits with at most 1024, more than any health. It knows the damage types of vanilla, not those of a data pack.

- `/kill` and `/damage` name a mob by its type.

- `/teleport` moves players only ([orewyn#1722](https://github.com/orewyn/orewyn/issues/1722)); a player moved to a player keeps their look.

- `/setblock` and `/fill` take no block data, and the `replace` filter of `/fill` is one block, not a tag or a state.

- `/clone` takes the IDs of orewyn's worlds after `from` and `to`, so `minecraft:the_nether` names a world called `the_nether`, not every Nether.
- `/clone` does not copy the block ticks that still wait, such as that of a repeater on its way ([orewyn#2086](https://github.com/orewyn/orewyn/issues/2086)). It writes a large box over several ticks, and a reload or a trap during them leaves the box half written. The client does not complete the words after the destination, a property that the `filtered` block has not takes nothing instead of an error, and a position outside the world answers "That position is not loaded".

- `/msg` reaches players of this instance only.

- `/playsound` has no `min-volume`, and does not say when a player is too far to hear.

- `/give` takes an item without components.
- `/effect` and `/gamemode` act on players only, not on mobs ([orewyn#1722](https://github.com/orewyn/orewyn/issues/1722)).
