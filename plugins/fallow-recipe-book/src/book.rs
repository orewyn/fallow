//! Using a knowledge book, as vanilla's `KnowledgeBookItem`.

use alloc::format;

use orewyn::nbt_data::Tag;
use orewyn::prelude::*;
use orewyn::{data_packs, vanilla_data};

use crate::unlock;

const BOOK: &str = "minecraft:knowledge_book";

/// Uses the knowledge book in the hand of `event`, if there is one: unlocks the recipes of
/// its component `minecraft:recipes` and uses the book up, which creative mode does not. As
/// in vanilla, a book with no recipes does nothing, and one that names a recipe that does not
/// exist unlocks none, and both are used up. Call it from `orewyn:player/use-item`. It needs
/// the permissions `host:clients/read`, `host:data-packs/read`, `host:inventory/read`, `host:inventory/write`,
/// `host:players/read`, `host:progress/read`, `host:progress/write` and
/// `host:vanilla-data/read`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn use_knowledge_book(ctx: &mut Ctx, event: &PlayerUseItem) -> Result<(), Error> {
    if event.item.as_deref() != Some(BOOK) {
        return Ok(());
    }
    let player = event.player;
    let mode = ctx.game_mode(player)?;
    if mode == GameMode::Spectator {
        return Ok(());
    }
    let slot = match event.hand {
        Hand::Main => slot::hotbar(ctx.held_slot(player)?),
        Hand::Off => slot::OFF_HAND,
    };
    let carried = ctx.inventory(player)?;
    let Some((_, book)) = carried
        .into_iter()
        .find(|s| s.0 == slot && s.1.id() == BOOK)
    else {
        return Ok(());
    };
    let recipes: Vec<&str> = match book.get("minecraft:recipes") {
        Some(Tag::List(list)) => list.iter().filter_map(string).collect(),
        _ => Vec::new(),
    };
    let known = !recipes.is_empty() && recipes.iter().all(|r| exists(ctx, player, r));
    if known {
        for recipe in &recipes {
            unlock(ctx, player, recipe);
        }
        ctx.add_statistic(player, StatKind::Used, BOOK, 1)?;
    }
    if mode != GameMode::Creative {
        let left = book.amount().saturating_sub(1);
        let rest = (left > 0).then(|| book.count(left));
        ctx.set_slot(player, slot, rest.as_ref())?;
    }
    Ok(())
}

fn string(tag: &Tag) -> Option<&str> {
    match tag {
        Tag::String(text) => Some(text),
        _ => None,
    }
}

/// Whether the instance has the recipe `recipe`: one that the book shows, or one with a file,
/// such as a recipe of a stonecutter.
// ponytail: a stonecutting or smithing recipe that a plugin added counts as unknown, as no
// call tells of it; ask Orewyn for one if such a book matters.
fn exists(ctx: &Ctx, player: PlayerHandle, recipe: &str) -> bool {
    if ctx.recipes_to_give(player, recipe).is_ok() {
        return true;
    }
    let (namespace, name) = recipe.split_once(':').unwrap_or(("minecraft", recipe));
    let path = format!("data/{namespace}/recipe/{name}.json");
    matches!(data_packs::read(&path), Ok(Some(_))) || vanilla_data::read(&path).is_ok()
}
