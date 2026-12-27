//! An example plugin that adds a furnace recipe with `host:recipes`. A furnace that
//! `fallow:crafting` claims asks the instance for its recipes, so it cooks this one, which
//! wins over vanilla's stone.
#![no_std]
#![forbid(unsafe_code)]

use orewyn::prelude::*;

const RECIPE: &str = r#"{"type":"minecraft:smelting","ingredient":"minecraft:cobblestone",
    "result":{"id":"minecraft:diamond"},"cookingtime":40,"experience":1.0}"#;

#[orewyn::plugin(id = "example:crafting")]
#[derive(Default)]
struct Example;

#[orewyn::handlers(id = "example:crafting")]
impl Example {
    #[orewyn::react("orewyn:recipe/load")]
    #[allow(clippy::unused_self, reason = "the SDK calls a handler on the plugin")]
    fn load(&mut self, ctx: &mut Ctx, _: &Reaction<'_, RecipeLoad>) {
        if let Err(why) = ctx.add_recipe("example:cobblestone_to_diamond", RECIPE) {
            ctx.warn(why.message());
        }
    }
}
