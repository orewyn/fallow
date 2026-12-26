<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-hunger

by orewyn

The part `fallow-hunger`: what costs food, what food feeds, healing by food and starving. With the feature `library` it exports no plugin, so any plugin can link it.

## Run the plugin

The plugin `fallow:hunger` replaces orewyn's own hunger. Turn that off, and name the worlds: an extension without a `worlds` list runs in the default world only.

```toml
[plugins]
"vanilla:hunger" = false

[plugins."fallow:hunger"]
worlds = ["orewyn:*"]
```

Saved health, food and saturation are kept, because orewyn still saves them.

## Use the library

`Hunger` keeps the players of one plugin. Give it the events and call `tick` each tick; the plugin needs `host:players/state`, `host:players/change`, `host:worlds/read` and `host:clients/read`.

```rust
use fallow_hunger::Hunger;

let mut hunger = Hunger::default();
// On `orewyn:world/player-entered` and `player-left`:
hunger.entered(event.player, &event.world);
hunger.left(event.player);
// Reactions to `orewyn:player/exertion` and `consume-item`:
hunger.exertion(r.world, r.event);
hunger.consumed(r.world, r.event);
// In the tick:
hunger.tick(ctx)?;
```

`FoodData` and `food` are the rules alone, with no host call.

## What orewyn still does, and what differs

orewyn keeps the eating itself, the effects of food and drink, and what each action costs. The SDK is short of these:

- No call for exhaustion: the plugin keeps it and the heal timer in memory, so a rejoin or a reload starts them at zero. After a reload a player is known again from its next event.
- No call that heals by an amount: the plugin sets health, which overwrites damage of the same tick.
- Exertion arrives in the tick after the act, so food falls one tick later than in vanilla.
- `eating.json` of orewyn's recorded cases is not run here: it records effects, which orewyn gives. `healing.json` and `movement.json` pass on every difficulty.
