//! What unlocks a recipe: using it, and the reward of a vanilla advancement.

use alloc::format;

use orewyn::prelude::*;
use orewyn::{data_packs, vanilla_data};
use serde_json::Value;

/// Unlocks `recipe`, such as `minecraft:oak_planks`, in the player's recipe book. A recipe
/// that the player has already, or that the book cannot show, such as one of a
/// stonecutter, is left alone. It needs the permission `host:progress/write`.
pub fn unlock(ctx: &mut Ctx, player: PlayerHandle, recipe: &str) {
    // The book refuses what it cannot show, and vanilla's advancements reward such too.
    let _ = ctx.give_recipe(player, recipe);
}

/// Unlocks the recipes that the advancement `advancement` rewards, as vanilla's data or a
/// data pack gives it. Only one in the namespace `minecraft` is read: Orewyn gives the
/// rewards of every other one itself. It needs the permissions `host:progress/write`,
/// `host:data-packs/read` and `host:vanilla-data/read`.
///
/// # Errors
///
/// When a data pack cannot be read, or the file is no JSON.
pub fn give_rewards(ctx: &mut Ctx, player: PlayerHandle, advancement: &str) -> Result<(), Error> {
    let Some(name) = advancement.strip_prefix("minecraft:") else {
        return Ok(());
    };
    let path = format!("data/minecraft/advancement/{name}.json");
    let file = match data_packs::read(&path)? {
        Some(file) => file,
        // One that a plugin added under this namespace has no file.
        None => match vanilla_data::read(&path) {
            Ok(file) => file,
            Err(_) => return Ok(()),
        },
    };
    let json: Value =
        serde_json::from_slice(&file).map_err(|e| Error::from(format!("{path}: {e}")))?;
    let recipes = json.pointer("/rewards/recipes").and_then(Value::as_array);
    for recipe in recipes.into_iter().flatten().filter_map(Value::as_str) {
        unlock(ctx, player, recipe);
    }
    Ok(())
}
