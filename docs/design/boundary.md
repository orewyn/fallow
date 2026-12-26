# The boundary between orewyn and fallow

> **orewyn is what every game needs. fallow is what makes it vanilla survival.**

fallow is a set of optional plugins for [orewyn](https://github.com/orewyn/orewyn), whose rules other plugins can link. An instance without fallow runs any minigame. An instance with it is a survival server.

**One question decides where a behaviour goes: would a minigame miss it?** If so, or if the client works it out by itself, it is orewyn's. If it exists only because vanilla survival has it, it is fallow's. orewyn's [What the core is](https://github.com/orewyn/orewyn/blob/main/docs/design/core.md) has the full table.

| | orewyn | fallow |
|---|---|---|
| Gives | Engines and the body of things | Rules, content and minds |
| Mobs | Health, gear, drops, saving, paths, senses, movement, the spawn cycle | What a zombie wants, what spawns in a swamp, breeding, taming, trade |
| Worlds | Storage, light, a flat world, the contract for generators | The overworld, the Nether, the End |
| Blocks | Placing, breaking, doors, chests, flowing water, falling sand, TNT | Growth, decay, fire spread, redstone |
| Players | Health, effects, death, respawn, using an item | Hunger, sleep |
| Time | A time and a weather that are set and shown | The day cycle, weather that changes, sleeping through the night |
| Commands | The registry, selectors, and commands that operate the instance (`stop`, `op`, `ban`) | The vanilla commands that change a game (`give`, `fill`, `execute`), functions, command blocks |
| Items | Inventories, screens, combat, the recipe matcher | Vanilla recipes, smelting, brewing, enchanting, anvils |
| Without the other | Complete | Does not run |

## Rules

- fallow uses the public SDK only: no private contract, no generated bindings, no copy of an SDK type. What it lacks, orewyn gets in public, for everyone. Such work is two issues: one in orewyn for the capability, and one here that it blocks.
- orewyn never depends on fallow and never names it in its code.
- fallow does what vanilla does, no more. A behaviour that vanilla does not have belongs in the plugin that wants it. A setting may turn vanilla behaviour off, not turn it into something else.
- "As in vanilla" is held to recordings of the vanilla server, not to memory.
- Data of Mojang is never committed here or put in a package. fallow reads what the instance extracted.
- fallow depends on no other plugin or library that is built on orewyn.
