<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="docs/brand/fallow-wordmark-on-light.svg" width="360">
</picture>

# Fallow

Fallow adds vanilla survival features to [Orewyn](https://github.com/orewyn/orewyn). It is a set of optional plugins.

Orewyn is modular and does not have many vanilla features by default. Install all of Fallow for a survival world, or only the parts that you need.

> [!NOTE]
> Fallow is an early preview. Many parts are not complete.

## What works

| Part | What you get |
|---|---|
| [World generation](docs/design/plugins.md#the-generator) | The vanilla overworld, Nether and End |
| [Growth](plugins/fallow-growth), [fire](plugins/fallow-fire), [copper](plugins/fallow-copper) | Crops, trees, decay, spreading fire, melting powder snow and copper ageing |
| [Mobs](plugins/fallow-mobs) | Zombies, husks and creepers that hunt players, slimes and magma cubes, animals, fish and squid that appear, axolotls that hunt and play dead, wander, follow food and swim, fish that school and pufferfish that puff up, bees that fill hives, hives that give honey, bats that hang in caves, monster spawners, polar bears that guard their cubs, cats and ocelots that fish wins over, foxes that sleep, hunt and carry what they find, sniffers that dig up ancient seeds, horses, donkeys and mules that are tamed by riding, copper golems that sort items, iron golems that defend villagers, snow golems that throw snowballs, golems built of blocks, and villagers that sleep, meet at the bell, hide from zombies and trade |
| [Redstone](plugins/fallow-redstone), [portals](plugins/fallow-portals) | Circuits, lighting portals, travel through them, eyes of ender and the exits of end gateways |
| [Equipment](plugins/fallow-equipment) | What worn gear gives, such as the Water Breathing of the turtle helmet |
| [Totem](plugins/fallow-totem) | The totem of undying of players and mobs |
| [Sculk](plugins/fallow-sculk) | Sculk sensors that wake to what moves and happens near them |
| [Trials](plugins/fallow-trials) | Trial spawners, and vaults that pay each player once for a trial key |
| [Hunger](plugins/fallow-hunger), [daylight](plugins/fallow-daylight) | Hunger, the day cycle, weather and beds |
| [Operator tools](plugins/fallow-operator-tools) | The debug stick and the levels of light blocks |
| [Block uses](plugins/fallow-block-uses) | Flower pots, cakes, pumpkins and the dragon egg |
| [Advancements](plugins/fallow-advancements) | The vanilla advancements and their rewards |
| [Recipe book](plugins/fallow-recipe-book) | Recipes that unlock as a player finds and crafts things |
| [Crafting](plugins/fallow-crafting) | Brewing stands, furnaces, campfires, enchanting tables, smithing tables, anvils, grindstones, looms, cartography tables, beacons and conduits |
| [Commands](plugins/fallow-commands) | Some vanilla commands, such as `/gamerule`, `/weather` and `/team` |
| [Admin commands](plugins/fallow-admin) | `/op`, `/kick`, `/ban`, `/pardon` and `/whitelist`, in a package of their own |

Each part has a README that lists what is missing. See [all parts](docs/design/plugins.md).

## Get Fallow

Download `fallow.wasm` from the newest [release](https://github.com/orewyn/fallow/releases), which comes out each week, and go to [Install](#install). The notes of each release name the [Orewyn release](https://github.com/orewyn/orewyn/releases) that it runs in.

## Build

To build it yourself, you need [rustup](https://rustup.rs), [Java 25](https://adoptium.net) or newer for tests, and an [Orewyn instance](https://github.com/orewyn/orewyn#run-orewyn).

1. Get Fallow.

   ```sh
   git clone https://github.com/orewyn/fallow.git
   cd fallow
   ```

2. Install the plugin tool from the Orewyn commit that `Cargo.lock` pins.

   ```sh
   rev=$(grep -m1 -o 'github.com/orewyn/orewyn#[0-9a-f]*' Cargo.lock | cut -d'#' -f2)
   cargo install --git https://github.com/orewyn/orewyn --rev "$rev" orewyn --bin cargo-orewyn --no-default-features --features cargo-orewyn --locked
   ```

3. Build the package.

   ```sh
   cargo orewyn build --release
   ```

`fallow.wasm` is now in `target/orewyn/`. It holds every part.

## Install

1. Copy `fallow.wasm` into the `plugins` folder of your instance.
2. Add this to `orewyn.toml`. It selects vanilla terrain and gives five parts and `/place` more memory and time:

   ```toml
   [worlds."orewyn:world"]
   generator = "fallow:world-gen"
   spawn = [0.5, 80.0, 0.5]

   [plugins."fallow:world-gen"]
   raise-limits = true

   [plugins."fallow:growth"]
   raise-limits = true

   [plugins."fallow:fire"]
   raise-limits = true

   [plugins."fallow:redstone"]
   raise-limits = true

   [plugins."fallow:crafting"]
   raise-limits = true

   [plugins."fallow:commands/place"]
   raise-limits = true
   ```

3. Restart the instance. The log names each plugin that starts.

Some parts replace rules that Orewyn has. The README of each of these parts gives the setting that turns off the Orewyn rule.

### Become an operator

`fallow.wasm` does not hold the commands that operate the instance. Copy `fallow-admin.wasm` into the `plugins` folder too, then type `op <your name>` on the console of the instance. [The admin commands](plugins/fallow-admin) may change who can join and who is an operator.

For one part only, copy `fallow-<part>.wasm` from the same folder. Do not install `fallow.wasm` and a part together.

## Contribute

- [CONTRIBUTING.md](CONTRIBUTING.md): how to make a change.
- [What belongs in Fallow](docs/design/boundary.md).
- [SECURITY.md](SECURITY.md): how to report a security flaw.

## Licence and contact

The Fallow code has the [MIT licence](LICENSE).

The Fallow contributors publish Fallow. Write to [hello@orewyn.com](mailto:hello@orewyn.com).

Not an official Minecraft product. Not approved by or associated with Mojang or Microsoft.
