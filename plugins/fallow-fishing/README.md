<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-fishing

by Orewyn

The part `fallow-fishing`: the plugin `fallow:fishing` and the rules of bites and catches, as vanilla has them. It is `no_std` on the Orewyn SDK.

A plugin of yours links the rules alone with the feature `library`, which leaves `fallow:fishing` out:

```toml
fallow-fishing = { git = "https://github.com/orewyn/fallow", features = ["library"] }
```

| Call | Rule |
|---|---|
| `Line::tick` | The wait, the fish that comes, the bite and the escape, with Lure, rain and a covered sky |
| `is_open_water`, `Spot::of` | The open water that treasure needs |
| `experience`, `counts_as_fish`, `velocity` | What reeling in a bite brings. A fish is what the merged item tag `minecraft:fishes` holds |
| `toward`, `block_of` | Where a fish shows around the bobber |

It makes no host call. The caller says what surrounds its line and shows what the `Sign`s say:

```rust
let mut line = fallow_fishing::Line::new(lure);
// Once each tick.
let open = || fallow_fishing::is_open_water(at, |block| spot(block));
if line.tick(around, open, &mut random) == fallow_fishing::Sign::Bite {
    // Tell the player.
}
```

[`examples/fishing`](../../examples/fishing) is a whole plugin that does this.

## The plugin

`fallow:fishing` takes the place of Orewyn's fish that bite. Turn that part off, or both bite:

```toml
[plugins]
"vanilla:fishing" = false
```

A rod still casts, floats, pulls and reels as Orewyn has it. The plugin adds the wait, the splashes and wake of a fish, the bite, and the catch from `minecraft:gameplay/fishing` with its experience.

## Differences

- Only the player who fishes sees and hears the fish.
- The wake of a fish does not drift to the sides.
