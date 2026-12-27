# Recordings of the vanilla server

"As in vanilla" is held to what the vanilla server does. A part keeps its cases and their recordings, and its tests play each case on a real instance with the plugin.

```
plugins/fallow-<part>/tests/vanilla/
  cases/<name>.json        written by hand
  recordings/<name>.json   written by `cargo xtask record`
```

[`fallow-growth`](../../plugins/fallow-growth/tests) is the first part that runs its cases this way.

## Record

Needs a JDK of Java 25 or newer (`$JAVA` picks the binary) and the network the first time. `record`, `check` and `bench-world-gen` then extract Minecraft's data into the SDK's checkout. They extract it again when an extraction stopped before its end. `--accept-eula` accepts the [Minecraft EULA](https://aka.ms/MinecraftEULA).

```sh
cargo xtask record fallow-growth --accept-eula
```

Each case is played in a vanilla server of its own, on a flat world. Record again when you change a case or when the SDK moves to a new version of Minecraft. Commit the recordings.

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
| `{"do": "break", "at"}` | Breaks the block |
| `{"do": "step", "ticks"}` | Lets so many ticks pass |
| `{"do": "random", "at", "times"}` | Random ticks, tried up to 40 times from the same blocks |

What a `random` step does is not the same from run to run. The recording holds each different outcome, and the test asks that every block is as before or as in one of them, and that something changed when vanilla changed something. The test ticks for longer than the recorder does, so give such a case blocks that end in a state that more ticks leave alone, such as leaves that decay.

## Run the cases

```sh
cd plugins/fallow-growth && cargo orewyn test
```

`cargo xtask check` runs them for each part that a change touches, and the full check for every part.

## What a recording holds

Block states of the case's own area, as seen from outside the server. No file of Mojang is committed ([ADR-0016](../adr/ADR-0016-no-vanilla-dumps.md)).
