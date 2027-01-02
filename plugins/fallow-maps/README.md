<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-maps

by Orewyn

The part `fallow-maps`: the plugin `fallow:maps`. A player who uses an empty map gets a new map of where they stand, at the closest scale, as in vanilla. Orewyn keeps and shows maps and makes none by itself. In creative the empty map stays, and a spectator gets none.

A filled map with eight paper around it in a crafting table or crafter makes a map one step further out, up to scale 4, as in vanilla. An explorer map does not extend. The new map starts blank.

A player who uses a filled map on a banner marks it on the map with its colour and name, and using the map on it again takes the mark off. A player in adventure mode or spectator mode marks nothing. A mark stays when its banner is broken ([Orewyn#4131](https://github.com/orewyn/orewyn/issues/4131)).

The land on a map is not drawn yet, so a new map is blank ([#317](https://github.com/orewyn/fallow/issues/317)).
