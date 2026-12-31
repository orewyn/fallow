<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-totem

by Orewyn

The part `fallow-totem`: a totem of undying in either hand saves the player or mob that holds it. It keeps 1 health, loses the totem and its effects, and gets Regeneration II, Absorption II and Fire Resistance. An undead mob gets no Regeneration. Those near see the animation. Nothing protects from the void or `/kill`.

With the feature `library` it exports no plugin, so any plugin can link `Totems`.

## Run the plugin

The plugin replaces Orewyn's totem of players (`replaces = ["vanilla:totem"]`), so no `[plugins]` key is needed.

## Differences

- The totem is taken and the effects are given one tick after the blow.
- Only `minecraft:totem_of_undying` protects, not another item with the `death_protection` component.
- Data pack advancements on `used_totem` other than vanilla's are not given.
