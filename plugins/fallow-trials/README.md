<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-trials

by Orewyn

The part `fallow-trials`: the plugin `fallow:trials` and the rules of trial spawners and vaults, as vanilla has them. It is `no_std` on the Orewyn SDK.

A plugin of yours links the rules alone with the feature `library`, which leaves `fallow:trials` out:

```toml
fallow-trials = { git = "https://github.com/orewyn/fallow", features = ["library"] }
```

| Call | Rule |
|---|---|
| `tick` | One tick of a spawner: detection, waves, rewards, the rest and ominous fights. It asks a `Room` for what it needs |
| `FullConfig::of_entity`, `Config` | The settings, inline in the block entity or named in vanilla's `trial_spawner` data, and how a fight grows with the players |
| `Spawner` | The state, in vanilla's keys of the block entity |
| `item`, `worn`, `health`, `height` | The gear and rewards of loot tables, and what the plugin must know of a mob |
| `vault::Machine` | A tick of a vault and a key in it. It asks a `vault::Room` for what it needs |
| `vault::Config`, `vault::Vault` | The settings and what a vault remembers, in vanilla's keys of the block entity |

## The plugin

A spawner wakes for a player in survival or adventure mode whom it sees. The fight grows with each further player. When all its mobs are dead it throws out one reward for each player and rests. A player with Bad Omen or Trial Omen turns it ominous: better gear, items that fall on the fight and ominous keys. The state is saved in the block entity, so a fight goes on after a restart.

A vault wakes for a player within 4 blocks whom it has not paid, and shows another item of its loot every second. Its key (a trial key, or what its `config` names, as the ominous vaults of trial chambers name the ominous trial key) makes it throw out what its loot table gives, rolled with the player's luck. It pays each player once and remembers the last 128, also after a restart.

It needs a world with physics, and the vanilla data that the instance extracted.

## What differs from vanilla

| Vanilla | This plugin | Why |
|---|---|---|
| The mobs fight | They stand still | Monsters have no mind yet ([#10](https://github.com/orewyn/fallow/issues/10)) |
| Baby zombies are small, slimes have sizes | Zombies are adult, slimes keep the size that Orewyn gives them | `spawn_mob` takes no entity data |
| Equipped gear never drops | The drop of gear follows Orewyn | No call sets the drop chance |
| An item hovers before it drops | It falls at once | |
| A spawner with `required_player_range` over 16 wakes from that far | It wakes from about 16 blocks | Only the chunks around a player are searched |
| Spawn eggs set the mob | Orewyn refuses the egg | |
| Particles of spawning and the omen | Sounds only | |
| Glass does not hide a player or a place to spawn at | It does | The host traces collision shapes |
| The loot of a vault knows who opens it | It knows the key and the luck | A loot roll takes no player |

## Mobs and numbers

The plugin spawns its mobs with `spawn_mob` and keeps their numbers under `fallow:mobs` in the block entity.
