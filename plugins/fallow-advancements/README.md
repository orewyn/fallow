<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-advancements

by Orewyn

The part `fallow-advancements`: vanilla's advancements and their rewards. With the feature `library` it is `no_std` rules on the Orewyn SDK with no plugin, so any plugin can link it. Orewyn awards the advancements, shows them, gives the rewards and keeps the progress.

## Run the plugin

The plugin `fallow:advancements` replaces Orewyn's own tree. Turn that off:

```toml
[plugins]
"vanilla:advancements" = false
```

While Orewyn's tree is on, the plugin adds nothing and says so in the log. It reads the tree from the extracted vanilla data and adds it under vanilla's names, so saved progress is kept.

`voluntary_exile`, `play_jukebox_in_meadows`, `repair_wolf_armor` and `silk_touch_nest` show and are never earned, as with Orewyn's tree: Orewyn cannot check one of their conditions yet.

## Data packs

A vanilla advancement that a data pack replaces stays the pack's: the plugin does not add it. Two things differ from Orewyn's tree:

- A plugin cannot see the filter of a data pack, so an advancement that a filter takes away is added.
- A pack that replaces one of these and arrives by `/reload` takes effect after a restart.

## Use the library

`add_vanilla` adds the advancements whose names you keep. Call it in a reaction to `orewyn:advancement/load`:

```rust
#[orewyn::react("orewyn:advancement/load")]
fn load(&mut self, ctx: &mut Ctx, _: &Reaction<'_, AdvancementLoad>) {
    if let Err(why) = fallow_advancements::add_vanilla(ctx, |name| name.starts_with("story/")) {
        ctx.warn(why.message());
    }
}
```

Your plugin needs the permissions `host:advancements/write`, `host:data-packs/read`, `host:log/write` and `host:vanilla-data/read`. [`examples/story`](../../examples/story) is a whole plugin that does this.
