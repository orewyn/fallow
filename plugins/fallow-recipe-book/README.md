<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../docs/brand/fallow-wordmark-on-dark.svg">
  <img alt="Fallow" src="../../docs/brand/fallow-wordmark-on-light.svg" width="160">
</picture>

# fallow-recipe-book

by Orewyn

The part `fallow-recipe-book`: players unlock vanilla's recipes. With the feature `library` it is `no_std` rules on the Orewyn SDK with no plugin, so any plugin can link it. Orewyn has the recipe book: it shows it, saves it and, with the game rule `limited_crafting`, crafts only what is in it.

## Run the plugin

The plugin `fallow:recipe-book` unlocks recipes. Orewyn unlocks none of its own, so it needs no setting.

Orewyn holds no vanilla recipes. Run `fallow:crafting` too, or there is nothing to unlock. It has no vanilla advancements either: without `fallow:advancements`, only a used recipe unlocks.

A player unlocks a recipe when:

- they take what the recipe made from a crafting grid or a furnace;
- they complete an advancement of the namespace `minecraft` that rewards it, which is how finding an ingredient unlocks what it makes;
- they use a knowledge book that names it. The book is used up, except in creative mode. As in vanilla, a book with no recipes, or with one that does not exist, unlocks nothing and is used up too. A stonecutting or smithing recipe that a plugin added counts as one that does not exist.

A furnace that a plugin runs, such as one of `fallow:crafting`, names no recipe to Orewyn, so taking from it unlocks nothing. The advancements of its ingredients still do.

## Use the library

`unlock` unlocks one recipe, `give_rewards` the recipes that a vanilla advancement rewards, and `use_knowledge_book` what the book in a player's hand names:

```rust
#[orewyn::react("orewyn:player/join")]
fn join(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerJoin>) {
    let planks = "minecraft:recipes/decorations/crafting_table";
    if let Err(why) = fallow_recipe_book::give_rewards(ctx, r.event.player, planks) {
        ctx.warn(why.message());
    }
}
```

Your plugin needs the permissions `host:data-packs/read`, `host:log/write`, `host:progress/write` and `host:vanilla-data/read`. `use_knowledge_book` also needs `host:clients/read`, `host:inventory/read`, `host:inventory/write`, `host:players/read` and `host:progress/read`. [`examples/starter-recipes`](../../examples/starter-recipes) is a whole plugin that does this.
