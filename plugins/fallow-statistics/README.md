<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-statistics

by orewyn

The part `fallow-statistics`: counting what vanilla counts. With the feature `library` it is `no_std` rules on the orewyn SDK with no plugin, so any plugin can link it. orewyn stores and shows the statistics; plugins add to them. What a player can climb is what the merged block tag `#minecraft:climbable` holds. `Surface::of` takes that answer, as `Ctx::block_tagged` gives it.

## Run the plugin

The plugin `fallow:statistics` replaces orewyn's own counting. Turn that off, or each act counts twice.

```toml
[plugins]
"vanilla:statistics" = false
```

Saved statistics are kept: the plugin only adds to them, and sets to zero what vanilla starts again.

## Use the library

| Call | On | Counts |
|---|---|---|
| `Counter::tick` | each tick | `play_time`, `total_world_time`, `time_since_death`, `time_since_rest`, `sneak_time` |
| `Counter::moved` | `orewyn:player/move` | walk, sprint, crouch, swim, on and under water, climb, fly, aviate, `jump` |
| `Counter::slept`, `woke` | `sleep`, `wake` | `sleep_in_bed`, `sleep_in_straw_bed`, `time_since_rest` |
| `Counter::died` | `death` | `deaths`, `player_kills`, killed and killed by a player |
| `Counter::displaced`, `left` | teleport, respawn, world change, leave | nothing: a jump of the position is no move |
| `mined` | `break-block` | mined, and the tool as used |
| `placed`, `bucket`, `ignited`, `consumed` | `place-block`, `use-bucket`, `ignite`, `consume-item` | used; `fill_cauldron`, `use_cauldron` |
| `broke` | `damage-item` | broken |
| `dropped` | `drop-item` | dropped, `drop` |
| `picked_up` | `pickup-item` | picked up |
| `crafted` | `container-craft` | crafted |
| `opened` | `container-open` | the counters of opening and using a block with a screen |
| `travel`, `opened_counter`, `Surface::of` | | the rules alone, with no host call |

```rust
let mut counter = fallow_statistics::Counter::default();
// In a handler of `orewyn:player/move`:
counter.moved(ctx, r.world, r.event)?;
```

[`examples/statistics`](../../examples/statistics) is a whole plugin that does this.

## What is not counted

The SDK does not tell a plugin of these, so they stay at zero with orewyn's counting off:

- `leave_game`: a player who left has no live handle.
- `fall_one_cm`: no fall and no fall distance.
- `damage_dealt`, `damage_taken`, `damage_resisted`, `damage_absorbed`, `damage_blocked_by_shield`: the damage event has what goes into the reductions, not what comes out.
- Killed by a mob: the death event names no mob.
- Dropped on death, and what a closing screen or a full inventory throws out.
- Crafted by a shift click, and what is taken out of a furnace.
- Used, for items that raise none of the events above: tools on a block (hoe, shovel, axe, shears), bone meal, bows, crossbows, tridents, thrown items, rockets, rods, leads, boats, minecarts, hanging entities, dyes on signs, lodestone compasses, books put into lecterns and shelves, decorated pots, totems.
- `open_*` and `interact_with_*` of what has no screen: `interact_with_campfire`.
- `eat_cake_slice`, `pot_flower`, `tune_noteblock`, `play_noteblock`, `bell_ring`, `play_record`, `enchant_item`, `animals_bred`, `talked_to_villager` and `traded_with_villager` (which `fallow:mobs/villager` counts itself), `target_hit`, `fish_caught`.
- `clean_armor`, `clean_banner`, `clean_shulker_box`, and the use of a cauldron with a bottle.
