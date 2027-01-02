//! `/recipe`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

/// What `/recipe` did for one player.
#[derive(Debug, Clone, PartialEq)]
pub struct RecipeChange {
    /// How many recipes it unlocked or locked.
    pub count: u32,
    /// What vanilla says about it.
    pub said: Text,
}

/// Unlocks, or else locks, `recipe` (an ID, or `*` for every one) for each player of `who`.
///
/// # Errors
///
/// When the recipe book has no such recipe or a handle is gone.
pub fn change_recipes(
    ctx: &mut Ctx,
    who: &[PlayerHandle],
    give: bool,
    recipe: &str,
) -> Result<Vec<RecipeChange>, Error> {
    let mut changes = Vec::with_capacity(who.len());
    for &player in who {
        // Asked before the change, which applies after the handler.
        let count = if give {
            ctx.recipes_to_give(player, recipe)
        } else {
            ctx.recipes_to_take(player, recipe)
        };
        let count = count.map_err(|_| Error::from(format!("Unknown recipe '{recipe}'")))?;
        if give {
            ctx.give_recipe(player, recipe)?;
        } else {
            ctx.take_recipe(player, recipe)?;
        }
        let name = ctx.player_name(player)?;
        let said = match (count, give) {
            (0, true) => text!("No new recipes were learned"),
            (0, false) => text!("No recipes could be forgotten"),
            (n, true) => text!("Unlocked {n} recipe(s) for {name}"),
            (n, false) => text!("Took {n} recipe(s) from {name}"),
        };
        changes.push(RecipeChange { count, said });
    }
    Ok(changes)
}
