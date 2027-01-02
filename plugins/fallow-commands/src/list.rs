//! `/list`, with vanilla's message.

use alloc::format;

use orewyn::prelude::*;

use crate::common::Said;

/// The players that `viewer` sees listed, by name, with their UUIDs for `/list uuids`.
/// `None` is the console, which sees everyone.
///
/// # Errors
///
/// When the handle is stale or a permission is missing.
pub fn list_players(
    ctx: &mut Ctx,
    viewer: Option<PlayerHandle>,
    uuids: bool,
) -> Result<Said, Error> {
    let listed = ctx.players_listed_to(viewer)?;
    let mut names: Vec<String> = listed
        .into_iter()
        .map(|p| {
            if uuids {
                format!("{} ({})", p.name, p.uuid)
            } else {
                p.name
            }
        })
        .collect();
    names.sort();
    let (count, max, names) = (names.len(), ctx.max_players(), names.join(", "));
    let said = text!("There are {count} of a max of {max} players online: {names}");
    Ok(Said::new(said, count))
}
