<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-portals

by Orewyn

The part `fallow-portals`: fire that lights an obsidian frame, Nether portals that go out when their frame breaks, travel through Nether and end portals with the search for the partner portal or its building, eyes of ender that fill end portal frames and open the portal, thrown eyes of ender that fly towards the nearest stronghold, and the exit of a new end gateway. The rules are those of vanilla. With the feature `library` it exports no plugin, so any plugin can link `Portals`; the crate docs show how. As in vanilla, a frame is made of what the block tag `#minecraft:nether_portal_frame` holds and fire is what `#minecraft:fire` holds, with the additions of data packs.

## Run the plugin

The plugin claims the placing of fire, the shape of Nether portals and the use of end portal frames, so Orewyn's rules do not run for them. Turn Orewyn's travel off, so that a traveller is not sent twice:

```toml
[plugins]
"vanilla:portals" = false
``` A thrown eye needs a world whose generator has structures, such as `fallow:world-gen`: with no stronghold to be found, the eye stays in the hand.

A thrown eye tells `minecraft:used_ender_eye`, so an advancement can ask for it, as [`examples/explorer`](../../examples/explorer) does. A plugin that links `Portals` passes on `orewyn:player/use-item`, its structure answers and its timers to `use_item`, `located` and `fly`, and reads `host:player/position` as the query `players`.

## Travel

A player that `orewyn:player/portal` names a world for goes there, after the delay that Orewyn counts. Another plugin can cancel the travel or name another world, as [`examples/twin-worlds`](../../examples/twin-worlds) does.

- A Nether portal looks for the nearest portal within 16 blocks of the scaled place in the Nether, or 128 in the overworld. Without one it builds a portal as vanilla does.
- An end portal leads to the platform at 100, 49, 0 of an End, and to the spawn point of any other world.

A plugin that links `Portals` calls `travel` from its handler of `orewyn:player/portal`, `seek_travels` on a timer and `points_found` with the answers of the searches. The crate docs show how.

## End gateways

A gateway of the End with no exit gets one when a player, an entity or an ender pearl enters it. The plugin looks outward from the middle of the End, as vanilla does, for end stone on the outer islands, and makes a small island where there is none. It builds a gateway there that leads back. For a seed, it is the place that vanilla picks.

The traveller waits while the chunks on the way are loaded or generated, for at most 60 seconds. A gateway in another world stays as it is. See [ADR-0030](../../docs/adr/ADR-0030-the-exit-of-a-gateway-is-found-over-ticks.md).

## What Orewyn still does

It counts the time in a portal, raises `orewyn:player/portal` with the world that the config links, carries a traveller through a gateway that has an exit, and places a frame with its facing.

## Differences

- A change in front of or behind a portal puts it out if its frame is not whole, such as a portal that a command set without one.
- A travel takes some ticks more, to load the destination and to search it. Travellers are searched for one at a time.
- A dimension type of a data pack counts as tall as the overworld when a portal is built.
- A reload forgets a travel that is open. The player travels after it stepped out of the portal and back in.
- A reload forgets a search for an exit that is open. The next entry after the wait starts it again.
- The eye that a frame takes, or that is thrown, may come from another slot than the hand that clicked.
- A thrown eye leaves the hand when the search is answered, some ticks after the click.
- An eye starts at the height of a standing player, also for one who sneaks.
- A reload of the plugin ends the eyes in the air: they are removed and drop nothing.
