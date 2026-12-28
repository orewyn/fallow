//! Vanilla's answers of `/item`.

use alloc::format;

use orewyn::prelude::*;

use super::holder::Holder;
use super::{ItemChange, ItemPlace, ItemRequest};

/// `[Diamond]`, as vanilla names an item in a message.
pub(crate) fn named(ctx: &mut Ctx, item: &Item) -> Text {
    let id = item
        .id()
        .strip_prefix("minecraft:")
        .unwrap_or_else(|| item.id());
    let name = if let Some(name) = item.name_text() {
        Text::plain(name)
    } else {
        let id = id.replace('/', ".");
        let block = ctx.block_state(&format!("minecraft:{id}")).is_ok();
        let kind = if block { "block" } else { "item" };
        Text::translate(format!("{kind}.minecraft.{id}"), [])
    };
    text!("[").then(name).then(text!("]"))
}

/// The answer after each of the `targets` got `changed` slots changed.
///
/// # Errors
///
/// When none of them has the slot.
pub(super) fn said(
    ctx: &mut Ctx,
    request: &ItemRequest,
    targets: &[Holder],
    changed: &[usize],
) -> Result<(u32, Text), Error> {
    let total: usize = changed.iter().sum();
    if total == 0 {
        let name = &request.target.name;
        return Err(Error::from(format!("The target does not have slot {name}")));
    }
    let hit: Vec<&Holder> = targets
        .iter()
        .zip(changed)
        .filter_map(|(target, &slots)| (slots > 0).then_some(target))
        .collect();
    let (verb, with) = match &request.change {
        ItemChange::Modify(_) => ("Modified", None),
        ItemChange::With(item, _) => ("Replaced", Some(named(ctx, item))),
        ItemChange::From { .. } => ("Replaced", None),
    };
    let start: String = match (&request.target.place, hit.as_slice()) {
        (ItemPlace::Block(BlockPos { x, y, z }), _) => {
            format!("{verb} {total} slot(s) at {x}, {y}, {z}")
        }
        (_, [Holder::Player { name, .. }]) => format!("{verb} {total} slot(s) on {name}"),
        (_, [Holder::Mob { kind, .. }]) => format!("{verb} {total} slot(s) on {kind}"),
        (_, many) => format!("{verb} slot(s) on {} entities", many.len()),
    };
    let text = match with {
        Some(item) => Text::plain(start).then(text!(" with ")).then(item),
        None => Text::plain(start),
    };
    Ok((u32::try_from(total).unwrap_or(u32::MAX), text))
}
