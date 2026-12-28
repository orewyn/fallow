//! The arguments of `/item` as a request holds them.

use fallow_commands::{ItemChange, ItemPlace, ItemSlots, ItemSpread};
use orewyn::cmd::Entity;
use orewyn::prelude::*;

pub(super) fn block(at: BlockPos, name: &str) -> ItemSlots {
    ItemSlots {
        place: ItemPlace::Block(at),
        name: name.into(),
    }
}

pub(super) fn entities(entities: Vec<Entity>, name: &str) -> ItemSlots {
    ItemSlots {
        place: ItemPlace::Entities(entities),
        name: name.into(),
    }
}

pub(super) fn from(mode: &str, source: ItemSlots, modifier: Option<&str>) -> ItemChange {
    ItemChange::From {
        spread: spread(mode),
        source,
        modifier: modifier.map(Into::into),
    }
}

/// The word after `/item` as the spread that it names.
fn spread(mode: &str) -> ItemSpread {
    match mode {
        "fill" => ItemSpread::Fill,
        "override" => ItemSpread::Override,
        _ => ItemSpread::Replace,
    }
}

/// The stack that `with` names.
pub(super) fn with(
    ctx: &mut Ctx,
    mode: &str,
    item: &str,
    count: Option<i64>,
) -> Result<ItemChange, Error> {
    let item = ctx.parse_item(item)?;
    let count = count.and_then(|c| u8::try_from(c).ok()).unwrap_or(1);
    let most = ctx.item_properties(item.id())?.max_stack.max(1);
    if u32::from(count) > u32::from(most) {
        let id = item.id();
        return Err(Error::from(format!("{id} can only stack up to {most}")));
    }
    Ok(ItemChange::With(item.count(count), spread(mode)))
}
