<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-portals

by orewyn

The part `fallow-portals`: fire that lights an obsidian frame, Nether portals that go out when their frame breaks, and eyes of ender that fill end portal frames and open the portal. The rules are orewyn's, ported from vanilla. With the feature `library` it exports no plugin, so any plugin can link `Portals`; the crate docs show how.

## Run the plugin

The plugin claims the placing of fire, the shape of Nether portals and the use of end portal frames, so orewyn's rules do not run for them.

```toml
[plugins."fallow:portals"]
worlds = ["orewyn:*"]
```

## What orewyn still does

Everything about travel: the links between worlds, the delay, the search for the partner portal and building one, the End's platform, `orewyn:player/portal`, and placing a frame with its facing. So leave `vanilla:portals` on. The SDK has no search for points of interest and no dimension of a world.

End gateways and throwing an eye of ender are not moved: orewyn has no throwing to move.

## Differences

- A change in front of or behind a portal puts it out if its frame is not whole, such as a portal that a command set without one.
- The End is known by the name `orewyn:world_the_end`.
- The eye that a frame takes may come from another slot than the hand that clicked.
