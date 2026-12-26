<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-fishing

by orewyn

The part `fallow-fishing`: the plugin `fallow:fishing` and the rules of bites and catches, as vanilla has them. It is `no_std` on the orewyn SDK.

A plugin of yours links the rules alone with the feature `library`, which leaves `fallow:fishing` out:

```toml
fallow-fishing = { git = "https://github.com/orewyn/fallow", features = ["library"] }
```

| Call | Rule |
|---|---|
| `Line::tick` | The wait, the fish that comes, the bite and the escape, with Lure, rain and a covered sky |
| `is_open_water`, `Spot::of` | The open water that treasure needs |
| `experience`, `counts_as_fish`, `velocity` | What reeling in a bite brings |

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

The plugin `fallow:fishing` does nothing yet: the SDK does not tell a plugin about the bobber of a fishing rod, so it cannot show a bite or give a catch ([ADR i0027](../../docs/adr/i0027-fishing-rules-before-the-rod.md)).
