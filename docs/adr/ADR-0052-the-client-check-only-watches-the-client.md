# ADR-0052. The client check only watches the client

## Context

`fallow:world-gen` is compared with recorded chunks block for block, but nothing showed that the real client accepts and draws what it makes: terrain, biomes, light and structures of three dimensions. The client has no console. It can be driven from inside by a program loaded into it, from outside by key presses, or not at all.

## Decision

`cargo xtask client-check` runs the client of Mojang on a virtual display and drives it not at all. It joins by its quick play argument, and the instance moves it with commands over its console. The pictures are taken from the display. A person judges them.

No program of fallow runs inside the client.

## Consequences

The check keeps no Java code, and a new version of Minecraft cannot stop it compiling. It cannot read what the client holds, press its keys or open its screens: it checks what can be seen. It is run by hand, as it needs a large download, a display, a Vulkan driver and several minutes.
