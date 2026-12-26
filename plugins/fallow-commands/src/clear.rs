//! `/clear`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

/// Takes up to `most` of the item `only` from `player`, or of everything when `only` is
/// `None`, and says how many it took. A `most` of 0 only counts them.
///
/// # Errors
///
/// When there is no such item, or the player is gone.
pub fn clear_items(
    ctx: &mut Ctx,
    player: PlayerHandle,
    only: Option<&str>,
    most: u32,
) -> Result<u32, Error> {
    if let Some(id) = only {
        ctx.item_properties(id)
            .map_err(|_| Error::from(format!("Unknown item '{id}'")))?;
    }
    let had: u32 = ctx
        .inventory(player)?
        .iter()
        .filter(|(_, item)| only.is_none_or(|id| item.is(id)))
        .map(|(_, item)| u32::from(item.amount()))
        .sum();
    if most == 0 {
        return Ok(had);
    }
    match only {
        Some(id) => ctx.take_items(player, id, most)?,
        None if most >= had => ctx.clear_inventory(player)?,
        None => {
            let mut left = most;
            for (slot, item) in ctx.inventory(player)? {
                let take = left.min(u32::from(item.amount()));
                if take == 0 {
                    break;
                }
                left -= take;
                let rest = item.amount() - u8::try_from(take).unwrap_or(u8::MAX);
                let rest = (rest > 0).then(|| item.count(rest));
                ctx.set_slot(player, slot, rest.as_ref())?;
            }
        }
    }
    Ok(had.min(most))
}

/// What `/clear` says after it took, or counted when `most` is 0, `total` items from `who`.
///
/// # Errors
///
/// When there were none, with vanilla's message.
pub fn clear_said(
    ctx: &mut Ctx,
    who: &[PlayerHandle],
    most: u32,
    total: u32,
) -> Result<Text, Error> {
    let whom = match who {
        [one] => format!("player {}", ctx.player_name(*one)?),
        many => format!("{} players", many.len()),
    };
    if total == 0 {
        return Err(Error::from(format!("No items were found on {whom}")));
    }
    Ok(if most == 0 {
        text!("Found {total} matching item(s) on {whom}")
    } else {
        text!("Removed {total} item(s) from {whom}")
    })
}
