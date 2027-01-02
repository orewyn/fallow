<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-fire

by Orewyn

The part `fallow-fire`: fire that ages, spreads and burns blocks away, lava that sets things alight, burning players, mobs and arrows that [melt powder snow](#powder-snow), and [burning projectiles](#projectiles) that light TNT and candles. The rules are those of vanilla. With the feature `library` it exports no plugin, so any plugin can link `Fire`. Where vanilla goes by a block tag, such as `#minecraft:infiniburn_overworld`, the rules follow the tags of the world's data packs.

[`examples/sparks`](../../examples/sparks) is a plugin of another author made from the library.

## Run the plugin

The plugin claims the scheduled tick of fire, the random tick of lava, what powder snow puts out and the projectile hits of TNT, candles and candle cakes, so Orewyn's rules do not run for them. It reads the vanilla data on its first call, so it needs raised limits.

```toml
[plugins."fallow:fire"]
raise-limits = true
```

## Projectiles

A projectile that is on fire primes the TNT that it hits and lights a candle or candle cake that is not under water. A mob's projectile leaves TNT alone while `mob_griefing` is off. A plugin that links the part calls `fallow_fire::struck` from `#[orewyn::struck]` for the blocks that it claims.

## Powder snow

A burning player, mob or arrow that powder snow puts out melts it, without drops. The snow stays where the player may not change blocks, and for a mob or an arrow while `mob_griefing` is off. A plugin that links the part calls `fallow_fire::doused` from `#[orewyn::doused]` for powder snow that it claims.

## The spread radius

`fire_spread_radius_around_player` holds as in vanilla. Fire and lava set fires only nearer than the radius to a player of the world who is no spectator: 128 blocks by default, nowhere at 0, wherever blocks tick at -1.

A plugin that links `Fire` calls `Fire::watch` every tick and declares the query that this package's `orewyn.toml` declares, with `host:players/read` and `host:clients/read`. Without the call, a positive radius stops all fire.

## Vanilla

The tests play the cases of `tests/vanilla` against what the vanilla server did ([recordings](../../docs/guides/recordings.md)).

## What Orewyn still does

Where fire can stay, soul fire, and lighting with flint and steel, fire charges, lightning and explosions.

## Differences

- The players are where they were at the last tick of the plugin.
- TNT that burns is not primed.
