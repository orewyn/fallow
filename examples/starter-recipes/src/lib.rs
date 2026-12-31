//! A plugin that gives a player who joins the recipe of the crafting table, with the library
//! of `fallow-recipe-book`.
#![no_std]
#![forbid(unsafe_code)]

use orewyn::prelude::*;

/// The advancement whose reward the player gets.
const TABLE: &str = "minecraft:recipes/decorations/crafting_table";

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
pub struct StarterRecipes;

#[orewyn::handlers]
impl StarterRecipes {
    #[orewyn::react("orewyn:player/join")]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn join(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerJoin>) {
        if let Err(why) = fallow_recipe_book::give_rewards(ctx, r.event.player, TABLE) {
            ctx.warn(why.message());
        }
    }
}
