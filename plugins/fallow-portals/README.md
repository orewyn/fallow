<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-portals

by orewyn

The part `fallow-portals`: fire that lights an obsidian frame, Nether portals that go out when their frame breaks, eyes of ender that fill end portal frames and open the portal, and thrown eyes of ender that fly towards the nearest stronghold. The rules are those of vanilla. With the feature `library` it exports no plugin, so any plugin can link `Portals`; the crate docs show how.

## Run the plugin

The plugin claims the placing of fire, the shape of Nether portals and the use of end portal frames, so orewyn's rules do not run for them. A thrown eye needs a world whose generator has structures, such as `fallow:world-gen`: with no stronghold to be found, the eye stays in the hand.

A thrown eye tells `minecraft:used_ender_eye`, so an advancement can ask for it, as [`examples/explorer`](../../examples/explorer) does. A plugin that links `Portals` passes on `orewyn:player/use-item`, its structure answers and its timers to `use_item`, `located` and `fly`, and reads `host:player/position` as the query `players`.

## What orewyn still does

Everything about travel: the links between worlds, the delay, the search for the partner portal and building one, the End's platform, `orewyn:player/portal`, and placing a frame with its facing. So leave `vanilla:portals` on. The plugin does not search for the partner portal.

End gateways are not moved.

## Differences

- A change in front of or behind a portal puts it out if its frame is not whole, such as a portal that a command set without one.
- The eye that a frame takes, or that is thrown, may come from another slot than the hand that clicked.
- A thrown eye leaves the hand when the search is answered, some ticks after the click.
- A shattering eye shows portal particles, not vanilla's level event 2003 ([orewyn#2261](https://github.com/orewyn/orewyn/issues/2261)).
- An eye starts at the height of a standing player, also for one who sneaks.
- A reload of the plugin ends the eyes in the air: they are removed and drop nothing.
