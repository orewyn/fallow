//! `/title`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

use crate::common::named;

/// What `/title` changes on a player's screen.
#[derive(Debug, Clone)]
pub enum TitleChange {
    /// Takes the title off the screen.
    Clear,
    /// Takes the title off and sets the times back.
    Reset,
    /// The title, which shows it.
    Title(Text),
    /// The subtitle of the title that shows next.
    Subtitle(Text),
    /// The text above the hotbar.
    ActionBar(Text),
    /// How long the next titles fade in, stay and fade out, in ticks.
    Times([u32; 3]),
}

/// Makes `change` for each player of `who` and answers as `/title` does.
///
/// # Errors
///
/// When a handle is gone.
pub fn change_title(
    ctx: &mut Ctx,
    who: &[PlayerHandle],
    change: &TitleChange,
) -> Result<Text, Error> {
    for &player in who {
        match change {
            TitleChange::Clear => ctx.hide_title(player)?,
            TitleChange::Reset => ctx.clear_title(player)?,
            TitleChange::Title(text) => ctx.set_title(player, text.clone())?,
            TitleChange::Subtitle(text) => ctx.set_subtitle(player, text.clone())?,
            TitleChange::ActionBar(text) => ctx.action_bar(player, text.clone())?,
            TitleChange::Times(times) => ctx.set_title_times(player, *times)?,
        }
    }
    let said = match change {
        TitleChange::Clear => "Cleared titles for",
        TitleChange::Reset => "Reset title options for",
        TitleChange::Title(_) => "Showing new title for",
        TitleChange::Subtitle(_) => "Showing new subtitle for",
        TitleChange::ActionBar(_) => "Showing new actionbar title for",
        TitleChange::Times(_) => "Changed title display times for",
    };
    let to = named(ctx, who)?;
    Ok(text!("{}", format!("{said} {to}")))
}
