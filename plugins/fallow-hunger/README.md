<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-hunger

by Orewyn

The part `fallow-hunger`: what costs food, what food feeds and does, healing by food and starving. With the feature `library` it exports no plugin, so any plugin can link it.

## Run the plugin

The plugin `fallow:hunger` runs hunger. Orewyn has none of its own, so it needs no setting.

Saved health, food and saturation are kept, because Orewyn still saves them.

## Use the library

`Hunger` keeps the players of one plugin. Give it the events and call `tick` each tick; the plugin needs `host:players/state`, `host:players/change`, `host:worlds/read` and `host:clients/read`. To drink ominous bottles it also claims `minecraft:ominous_bottle`, takes `host:players/read` and `host:display/write`, and declares `[plugin.queries.players]` with `read = ["host:player/position"]`, which says who hears the bottle break.

```rust
use fallow_hunger::Hunger;

let mut hunger = Hunger::default();
// On `orewyn:world/player-entered` and `player-left`:
hunger.entered(event.player, &event.world);
hunger.left(event.player);
// Reactions to `orewyn:player/exertion` and `consume-item`:
hunger.exertion(r.world, r.event);
hunger.consumed(r.world, r.event);
hunger.effects(ctx, r.event)?;
// In the tick:
hunger.tick(ctx)?;
```

`FoodData` and `food` are the rules alone, with no host call.

### The effects of food

Golden apples, raw chicken, rotten flesh, spider eyes, pufferfish, poisonous potatoes, milk and honey bottles give, take or clear effects. A suspicious stew gives what its
`suspicious_stew_effects` hold: 160 ticks for one without a duration, and its saturation feeds. An ominous bottle gives Bad Omen at the level of the bottle and breaks with a sound. Orewyn does this itself unless a plugin claims the item, so claim each one that you give effects for, with the permission `host:items/behaviour`:

```toml
[plugin.items]
"minecraft:golden_apple" = { ticks = 32, needs-hunger = false }
"minecraft:rotten_flesh" = { ticks = 32, needs-hunger = true }
"minecraft:honey_bottle" = { ticks = 40, needs-hunger = false }
```

For a suspicious stew, `Hunger::effects` reads the stack of the event, so `FoodEffect`
does not have it.

[`orewyn.toml`](orewyn.toml) has the whole list. A claimed food still feeds only through Orewyn's hunger or a plugin's. `food(item)` has the effect of each item, and `FoodEffect::apply` does it to a player:

```rust
use fallow_hunger::food;

#[orewyn::react("orewyn:player/consume-item")]
fn consumed(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerConsumeItem>) {
    if let Some(effect) = food(&r.event.item).and_then(|food| food.effect) {
        let roll = ctx.random(0).unit() as f32;
        let _ = effect.apply(ctx, r.event.player, roll);
    }
}
```

## What Orewyn still does, and what differs

Orewyn keeps the eating itself, the effects of potions, and what each action costs. The SDK is short of these:

- No call for exhaustion: the plugin keeps it and the heal timer in memory, so a rejoin or a reload starts them at zero. After a reload a player is known again from its next event.
- No call that heals by an amount: the plugin sets health, which overwrites damage of the same tick.
- Exertion arrives in the tick after the act, so food falls one tick later than in vanilla.
- Of `eating.json`, only the cases whose outcome no effect changes are run. `healing.json` and `movement.json` pass whole on every difficulty.
