# The client check

The real client visits the three dimensions of a world that `fallow:world-gen` makes, and keeps a screenshot of each step: terrain, biomes, light and structures.

```sh
cargo xtask client-check --accept-eula
```

`--accept-eula` accepts the [Minecraft EULA](https://aka.ms/MinecraftEULA). Name steps to take only those, such as `cargo xtask client-check --accept-eula fortress bastion`. `--settle SECONDS` is the time the client gets to draw each place before its picture is taken (60).

It needs:

- Linux with `xvfb`, `imagemagick` and a Vulkan driver. A software one does, such as `mesa-vulkan-drivers`.
- A JDK of Java 25 or newer (`$JAVA` picks the binary).
- The network the first time. The client, its libraries and its assets (600 MB) come from Mojang, checked by SHA-1, and stay in `target/client/`. Nothing of Mojang is committed.

## What it does

It builds the release instance of the SDK commit in `Cargo.lock` and the package of `fallow:world-gen`, starts an instance with an overworld, a Nether and an End of one seed, and starts the client on a virtual display, which joins as `Camera` in spectator mode. For each step it finds the place with `locate`, teleports the player there from the console, waits and takes a picture. No program runs inside the client.

## Read the result

`target/client-check/` holds `report.md`, one picture for each step, `instance/instance.log` and `client.log`. A step fails when `locate` finds nothing or the client ended. Whether a picture shows what it should is for a person to look at: **taken** does not mean right. File each thing that looks wrong as a bug.

The check is run by hand, not by `cargo xtask check`: it needs a large download and several minutes.
