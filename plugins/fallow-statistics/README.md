<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-statistics

by Orewyn

The part `fallow-statistics`: counting what vanilla counts. With the feature `library` it is `no_std` rules on the Orewyn SDK with no plugin, so any plugin can link it. Orewyn stores and shows the statistics; plugins add to them. What a player can climb is what the merged block tag `#minecraft:climbable` holds. `Surface::of` takes that answer, as `Ctx::block_tagged` gives it.

## Run the plugin

The plugin `fallow:statistics` counts what vanilla counts. Orewyn counts nothing of its own, so it needs no setting.

Saved statistics are kept: the plugin only adds to them, and sets to zero what vanilla starts again.

## Use the library

| Call | On `orewyn:player/…` | Counts |
|---|---|---|
| `Counter::tick` | each tick | `play_time`, `total_world_time`, `time_since_death`, `time_since_rest` (from 0 when a player lies down in a bed, and not while they lie), `sneak_time`, and the kept moves |
| `Counter::moved` | `move` | nothing yet: it keeps the move, unless the player is leaving |
| `Counter::write_moves` | each tick, if not `Counter::tick` | the kept moves: walk, sprint, crouch, swim, on and under water, climb, fly, aviate, `jump` |
| `Counter::died` | `died` | `deaths`, what killed, `player_kills` and killed by a player |
| `Counter::displaced` | teleport, respawn, wake, world change | nothing: a jump of the position is no move |
| `Counter::leaving` | `quit` | the kept moves of the player, with the stance last asked |
| `Counter::left` | leave | nothing: forgets the player |
| `used` | `used` | used |
| `mined` | `mined` | mined |
| `crafted` | `crafted` | crafted |
| `broke` | `broke` | broken |
| `dropped` | `dropped` | dropped, `drop` |
| `picked_up` | `picked-up` | picked up |
| `interacted` | `interacted` | what a player did with a block or an entity, such as `open_chest`, `sleep_in_bed`, `pot_flower` or `animals_bred` |
| `fell` | `fell` | `fall_one_cm` |
| `hurt` | `hurt` | `damage_taken`, `damage_resisted`, `damage_absorbed`, `damage_blocked_by_shield` |
| `hit` | `hit` | `damage_dealt` |
| `quit` | `quit` | `leave_game` |
| `travel`, `Surface::of` | | the rules alone, with no host call |

`Counter` makes no host call in `moved`: the tick counts all moves together, so a reader never sees a value that is a tick old. A player who leaves has its moves written at `quit`, and a move that comes after it at once.

```rust
// In a handler of `orewyn:player/fell`:
fallow_statistics::fell(ctx, r.event)?;
```

[`examples/statistics`](../../examples/statistics) is a whole plugin that counts the jumps and distances of a parkour course.

## What is not counted

A stop of the instance raises no `orewyn:player/quit`, so `leave_game` misses the players who are online then.
