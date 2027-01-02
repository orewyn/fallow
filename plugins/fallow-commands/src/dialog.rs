//! `/dialog`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

/// Shows each player of `who` the dialog `dialog` of the data packs or of vanilla, or with
/// `None` closes the one they have open. Answers with one message for each player.
///
/// # Errors
///
/// When there is no such dialog or a handle is gone.
pub fn change_dialog(
    ctx: &mut Ctx,
    who: &[PlayerHandle],
    dialog: Option<&str>,
) -> Result<Vec<Text>, Error> {
    let mut said = Vec::with_capacity(who.len());
    for &player in who {
        let name = ctx.player_name(player)?;
        said.push(if let Some(dialog) = dialog {
            ctx.show_named_dialog(player, dialog)
                .map_err(|_| Error::from(format!("Unknown dialog `{dialog}`")))?;
            text!("Displayed dialog to {name}")
        } else {
            ctx.close_any_dialog(player)?;
            text!("Cleared dialog for {name}")
        });
    }
    Ok(said)
}
