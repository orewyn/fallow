//! The plugin `fallow:recipe-book`, which this package and `plugins/fallow` compile.

use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:recipe-book")]
#[derive(Default)]
pub(crate) struct RecipeBook;

#[orewyn::handlers(id = "fallow:recipe-book")]
impl RecipeBook {
    #[orewyn::react("orewyn:player/used-recipe")]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn used(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerUsedRecipe>) {
        fallow_recipe_book::unlock(ctx, r.event.player, &r.event.recipe);
    }

    #[orewyn::react("orewyn:player/use-item")]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn used_item(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerUseItem>) {
        if let Err(why) = fallow_recipe_book::use_knowledge_book(ctx, r.event) {
            ctx.warn(why.message());
        }
    }

    #[orewyn::react("orewyn:advancement/done")]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn done(&mut self, ctx: &mut Ctx, r: &Reaction<AdvancementDone>) {
        let e = &r.event;
        if let Err(why) = fallow_recipe_book::give_rewards(ctx, e.player, &e.advancement) {
            ctx.warn(why.message());
        }
    }
}
