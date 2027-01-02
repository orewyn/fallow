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

`Hunger` keeps the players of one plugin. Give it the events and call `tick` each tick; the plugin needs the permissions and events that [`orewyn.toml`](orewyn.toml) lists.

```rust
use fallow_hunger::Hunger;

let mut hunger = Hunger::default();
// On `orewyn:world/player-entered` and `player-left`:
hunger.entered(event.player, &event.world);
hunger.left(event.player);
// Reactions to `orewyn:player/exertion`, `consume-item` and `teleport`:
hunger.exertion(r.world, r.event);
hunger.consumed(r.world, r.event);
hunger.effects(ctx, r.event)?;
hunger.teleported(ctx, r.event)?;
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

[`orewyn.toml`](orewyn.toml) has the whole list, chorus fruit included. A claimed food still feeds only through Orewyn's hunger or a plugin's. `food(item)` has the effect of each item, and `FoodEffect::apply` does it to a player:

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

### Chorus fruit

An eaten chorus fruit moves the player to a random place within 8 blocks that it fits in, gets it off what it rides and keeps the fruit on cooldown for a second. Another plugin can cancel the teleport on `orewyn:player/teleport`, as [`examples/anchor`](../../examples/anchor) does; the cause is `Plugin`. The sound and the trail of particles come only when the player moved.

`FoodEffect::apply` teleports too, without the sound and the trail, which are `Hunger::teleported`'s.

## What Orewyn still does, and what differs

Orewyn keeps the eating itself, the effects of potions, and what each action costs. The SDK is short of these:

- No call for exhaustion: the plugin keeps it and the heal timer in memory, so a rejoin or a reload starts them at zero. After a reload a player is known again from its next event.
- No call that heals by an amount: the plugin sets health, which overwrites damage of the same tick.
- Exertion arrives in the tick after the act, so food falls one tick later than in vanilla.
- A chorus fruit makes no portal particles around the player and no vibration, and the SDK has no call for either ([Orewyn#4096](https://github.com/orewyn/orewyn/issues/4096)).
- Every block that stops movement counts as a whole block when a chorus fruit looks for room, and a carpet or snow layer as none.
- A chorus fruit takes the height limits of vanilla's three dimensions; another dimension type gets the Overworld's.
- An Orewyn from before [Orewyn#4109](https://github.com/orewyn/orewyn/pull/4109) does not check the cooldown of a claimed item, so there only the client holds a chorus fruit back for the second.
- Of `eating.json`, only the cases whose outcome no effect changes are run. `healing.json` and `movement.json` pass whole on every difficulty.
