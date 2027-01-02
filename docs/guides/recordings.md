# Recordings of the vanilla server

"As in vanilla" is held to what the vanilla server does. A part keeps its cases and their recordings, and its tests play each case on a real instance with the plugin.

```
plugins/fallow-<part>/tests/vanilla/
  cases/<name>.json        written by hand
  recordings/<name>.json   written by `cargo xtask record`
```

[`fallow-growth`](../../plugins/fallow-growth/tests) and [`fallow-crafting`](../../plugins/fallow-crafting/tests) run their cases this way, with [`fallow-recorded`](../../crates/fallow-recorded).

## Record

Needs a JDK of Java 25 or newer (`$JAVA` picks the binary) and the network the first time. `--accept-eula` accepts the [Minecraft EULA](https://aka.ms/MinecraftEULA).

```sh
cargo xtask record fallow-growth --accept-eula
```

Each case is played in a vanilla server of its own, on a flat world. Fire spreads with no player near: the recorder sets `fire_spread_radius_around_player` to -1. Record again when you change a case or when the SDK moves to a new version of Minecraft. Commit the recordings.

`record`, `check` and `bench-world-gen` extract Minecraft's data into the SDK's checkout. They extract it again when an extraction stopped before its end.

## Write a case

Positions are relative to an origin. Under `y = 0` is stone.

```json
{
  "blocks": [
    {"at": [0, -1, 0], "state": "minecraft:farmland[moisture=7]"},
    {"at": [0, 0, 0], "state": "minecraft:wheat[age=6]"}
  ],
  "steps": [
    {"do": "use", "item": "minecraft:bone_meal", "against": [0, 0, 0], "face": "up"}
  ]
}
```

| Step | Does |
|---|---|
| `{"do": "use", "item", "against", "face"}` | Uses an item on a face of a block. The recorder has no player: bone meal comes from a dispenser west of the block, which must be free, and any other item must be a block, which is set at the face |
| `{"do": "break", "at"}` | Breaks the block. The test's player digs from `0.5 64 -3.5`, so keep it within reach |
| `{"do": "set", "at", "state"}` | Sets a block with its updates, as `/setblock` does |
| `{"do": "time", "at_time"}` | Sets the time of day |
| `{"do": "step", "ticks"}` | Lets so many ticks pass |
| `{"do": "random", "at", "times", "wait"}` | Random ticks, tried up to 1000 times from the same blocks. The test ticks for `wait` steps of 3 ticks, 20 without it |

The vanilla game stands still between steps and the test's instance runs. Give a `break` or `set` that schedules a tick `"then": <ticks>`, which the recorder lets pass before it looks.

What a `random` step does is not the same from run to run. The recording holds each different outcome, and the test asks that every block is as before or as in one of them, and that something changed when vanilla changed something. The test ticks for longer than the recorder does, so give such a case blocks that end in a state that more ticks leave alone, such as leaves that decay.

The age of a flame is not compared after a `random` step, since the test's flames tick on while it looks.

## Containers

A case of a station names the containers to look into, and can put items in them when it places them. It can also run the instance without a part of vanilla survival, so that only the plugin can do the work.

```json
{
  "without": ["vanilla:redstone"],
  "blocks": [
    {"at": [0, 0, 0], "state": "minecraft:furnace{cooking_total_time:200,Items:[{Slot:0b,id:\"minecraft:raw_iron\",count:1},{Slot:1b,id:\"minecraft:coal\",count:1}]}"}
  ],
  "containers": [[0, 0, 0]],
  "steps": [{"do": "step", "ticks": 300}]
}
```

Give a furnace its `cooking_total_time` (200 ticks, or 100 for a blast furnace or smoker). Without it vanilla cooks the first item of a furnace placed with a command at once.

The recording holds the slot, item and count of each stack after each step. The test opens the screen of each container and compares. It does not see components, so it cannot tell one potion from another. The test's ticks run on while it looks, about 35 ticks for each look, so count them and keep each look well away from the tick in which the station finishes.

## Players

A case that only a player can play names one: its `gamemode` (`survival` without it) and its `levels`. The recorder then joins the vanilla server with the SDK's test client, and the player stands four blocks north of the origin.

```json
{
  "player": {"levels": 30},
  "blocks": [{"at": [0, 0, 0], "state": "minecraft:anvil"}],
  "ignore": [[0, 0, 0]],
  "steps": [
    {"do": "give", "item": "minecraft:diamond_sword"},
    {"do": "interact", "at": [0, 0, 0]},
    {"do": "click", "slot": 30},
    {"do": "click", "slot": 0},
    {"do": "type", "text": "Sting"},
    {"do": "click", "slot": 2},
    {"do": "close"}
  ]
}
```

| Step | Does |
|---|---|
| `{"do": "give", "item"}` | Gives the player a stack, written as for `/give` with an optional count |
| `{"do": "clear"}` | Takes everything from the player, so that the next `give` goes into the hand |
| `{"do": "interact", "at"}` | The player right-clicks the top of the block with what it holds |
| `{"do": "click", "slot"}` | Left-clicks a slot of the open screen |
| `{"do": "type", "text"}` | Types in the name field of an anvil |
| `{"do": "close"}` | Closes the screen |
| `{"do": "tp", "to"}` | Puts the player in the middle of a block |

After each step the recording holds the player's experience level, the stacks of the open screen with their damage, and after a `step` the items that dropped. A test compares the same. It does not compare names, enchantments or other components.

| Key | Means |
|---|---|
| `data` | The properties of the screen to compare, such as the cost of an enchanting button. The others are not compared, since many are random |
| `effects` | Effects to look for at the end of the case, such as `speed` |
| `ignore` | Positions that are not compared, such as an anvil, which may wear |

The SDK's harness cannot press a button of a screen or choose a beacon's powers. No case can yet take an enchantment or set a beacon by its screen.

## Run the cases

```sh
cd plugins/fallow-growth && cargo orewyn test
```

`cargo xtask check` runs them for each part that a change touches, and the full check for every part.

## What a recording holds

Block states of the case's own area and the stacks of its containers, as seen from outside the server. No file of Mojang is committed ([ADR-0016](../adr/ADR-0016-no-vanilla-dumps.md)).
