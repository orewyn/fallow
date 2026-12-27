# ADR-0026. A claimed furnace asks the instance for its recipes first

## Context

A plugin that claims a furnace or a campfire replaces every recipe of the block, so the recipes that other plugins add with `host:recipes` would not cook. `ctx.cooking_recipe` answers from the recipes of the instance: vanilla's while `vanilla:crafting` is on, with the edits of all plugins, and only the added ones while it is off. `fallow:crafting` also reads vanilla's recipes from the extracted data.

## Decision

- `fallow:crafting` asks the instance first (`host:recipes/read`), and takes vanilla's recipe from the data only when the instance has none for the item.
- So a recipe of another plugin wins over vanilla's for the same item, as it does in a furnace that no plugin claims.
- When the question fails, the plugin logs why and uses the data.
- Smithing tables, anvils and brewing stands have no such question, so they know vanilla only.

## Consequences

- With `vanilla:crafting` on or off, a furnace cooks vanilla's recipes and those that plugins add.
- A vanilla cooking recipe that a plugin removes still cooks, because a missing recipe and a removed one give the same answer.
- A smithing recipe that another plugin adds does not work at a claimed table.
