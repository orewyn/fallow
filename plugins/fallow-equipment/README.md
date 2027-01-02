<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-equipment

by Orewyn

The part `fallow-equipment`: what worn gear gives its wearer. A turtle helmet gives 10 seconds of Water Breathing for as long as its wearer's eyes are out of water, so the effect runs down only below the surface. It shows its icon and no particles.

With the feature `library` it exports no plugin, so any plugin can link `turtle_helmets`.

## Run the plugin

The plugin `fallow:equipment` needs no setting. Orewyn gives the helmet its protection and no effect.

## Use the library

Call `turtle_helmets(ctx)` in the tick. The plugin needs `host:players/read`, `host:inventory/read`, `host:entities/any`, `host:blocks/read` and `host:players/change`, and a query of the players so that its tick runs.
