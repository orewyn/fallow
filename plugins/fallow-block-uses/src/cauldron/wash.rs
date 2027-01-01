//! What a water cauldron reads of an item's components, and what it takes off them.

use orewyn::nbt::Tag;
use orewyn::prelude::*;

const DYED: &str = "minecraft:dyed_color";
const PATTERNS: &str = "minecraft:banner_patterns";
const CONTENTS: &str = "minecraft:potion_contents";
const PLAIN_WATER: &str = "minecraft:water";

/// Whether `stack` is a water bottle.
pub(crate) fn water_potion(item: &str, stack: &Item) -> bool {
    // Vanilla also reads a potion written as its name alone.
    let potion = stack.get(CONTENTS).and_then(|contents| match contents {
        Tag::Compound(c) => c.get("potion"),
        other => Some(other),
    });
    item == "minecraft:potion" && matches!(potion, Some(Tag::String(p)) if p == PLAIN_WATER)
}

pub(super) fn water_bottle() -> Item {
    let water = [("potion".into(), Tag::String(PLAIN_WATER.into()))];
    Item::new("minecraft:potion").component(CONTENTS, Tag::Compound(water.into()))
}

/// `stack` as one `item` with the component `id` set to `value`, or gone, and all others.
fn changed(item: &str, stack: &Item, id: &str, value: Option<Tag>) -> Item {
    let clean = Item::new(item).damage(stack.used_durability());
    let kept = stack.components().filter(|(other, _)| *other != id);
    let clean = kept.fold(clean, |clean, (id, tag)| clean.component(id, tag.clone()));
    match value {
        Some(value) => clean.component(id, value),
        None => clean,
    }
}

/// One of `stack` washed, and the statistic of it; `None` where there is nothing to wash off.
pub(super) fn washed(
    ctx: &Ctx,
    item: &str,
    stack: &Item,
) -> Result<Option<(Item, &'static str)>, Error> {
    if stack.get(DYED).is_some() && ctx.item_tagged(item, "minecraft:cauldron_can_remove_dye")? {
        let clean = changed(item, stack, DYED, None);
        return Ok(Some((clean, "minecraft:clean_armor")));
    }
    if let Some(Tag::List(layers)) = stack.get(PATTERNS)
        && item.ends_with("_banner")
        && let Some((_, left)) = layers.split_last()
    {
        let left = (!left.is_empty()).then(|| Tag::List(left.to_vec()));
        let clean = changed(item, stack, PATTERNS, left);
        return Ok(Some((clean, "minecraft:clean_banner")));
    }
    // The plain box has another name, so this one is no `_shulker_box`.
    Ok(item.ends_with("_shulker_box").then(|| {
        let clean = changed("minecraft:shulker_box", stack, "", None);
        (clean, "minecraft:clean_shulker_box")
    }))
}
