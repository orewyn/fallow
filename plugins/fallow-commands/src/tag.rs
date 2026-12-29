//! `/tag`, with vanilla's messages.

use alloc::collections::BTreeSet;
use alloc::format;

use orewyn::cmd::Entity;
use orewyn::prelude::*;

use crate::common::Said;
use crate::teleport::called;

/// Whether to add or to remove a tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagChange {
    /// `tag ... add`.
    Add,
    /// `tag ... remove`.
    Remove,
}

/// `/tag <targets> add|remove <name>`. The number counts those that changed.
///
/// # Errors
///
/// When no target changed, with vanilla's message.
pub fn change_tag(
    ctx: &mut Ctx,
    targets: &[Entity],
    change: TagChange,
    tag: &str,
) -> Result<Said, Error> {
    let add = change == TagChange::Add;
    let mut changed = 0;
    for target in targets {
        let has = ctx.tags_any(&target.uuid)?.iter().any(|t| t == tag);
        if has == add {
            continue;
        }
        if add {
            ctx.add_tag_any(&target.uuid, tag)?;
        } else {
            ctx.remove_tag_any(&target.uuid, tag)?;
        }
        changed += 1;
    }
    if changed == 0 {
        return Err(Error::new(if add {
            "Target either already has the tag or has too many tags"
        } else {
            "Target does not have this tag"
        }));
    }
    let (did, to) = if add {
        ("Added", "to")
    } else {
        ("Removed", "from")
    };
    let whom = match targets {
        [one] => called(ctx, one)?,
        many => format!("{} entities", many.len()),
    };
    let said = Text::plain(format!("{did} tag '{tag}' {to} {whom}"));
    Ok(Said::new(said, changed))
}

/// `/tag <targets> list`. The number counts the different tags.
///
/// # Errors
///
/// When there is no target, or a target is gone.
pub fn list_tags(ctx: &mut Ctx, targets: &[Entity]) -> Result<Said, Error> {
    let mut all = BTreeSet::new();
    for target in targets {
        all.extend(ctx.tags_any(&target.uuid)?);
    }
    let count = all.len();
    let names = all.into_iter().collect::<Vec<String>>().join(", ");
    let message = match targets {
        [] => return Err(Error::new("No entity was found")),
        [one] if count == 0 => format!("{} has no tags", called(ctx, one)?),
        [one] => format!("{} has {count} tag(s): {names}", called(ctx, one)?),
        many if count == 0 => format!("There are no tags on the {} entities", many.len()),
        many => format!(
            "The {} entities have {count} total tag(s): {names}",
            many.len()
        ),
    };
    Ok(Said::new(Text::plain(message), count))
}
