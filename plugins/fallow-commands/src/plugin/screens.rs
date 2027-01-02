//! The commands that change what a player sees: `/title`, `/recipe` and `/dialog`.

use fallow_commands::{TitleChange, change_dialog, change_recipes, change_title};
use orewyn::cmd::Duration;
use orewyn::prelude::*;

/// `/title`.
#[orewyn::plugin(id = "fallow:commands/title")]
pub(crate) struct TitleCommand;

/// The ticks of a duration.
fn ticks(duration: Duration) -> u32 {
    u32::try_from(duration.as_millis() / 50).unwrap_or(u32::MAX)
}

fn title_said(
    ctx: &mut Ctx,
    cmd: &Command,
    who: &[PlayerHandle],
    change: &TitleChange,
) -> Result<(), Error> {
    let said = change_title(ctx, who, change)?;
    cmd.succeed(ctx, said);
    Ok(())
}

#[orewyn::handlers(id = "fallow:commands/title")]
impl TitleCommand {
    /// Shows titles and the action bar
    #[orewyn::command("title <targets:players> clear", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn clear(&mut self, ctx: &mut Ctx, cmd: &Command, who: &[PlayerHandle]) -> Result<(), Error> {
        title_said(ctx, cmd, who, &TitleChange::Clear)
    }

    #[orewyn::command("title <targets:players> reset", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn reset(&mut self, ctx: &mut Ctx, cmd: &Command, who: &[PlayerHandle]) -> Result<(), Error> {
        title_said(ctx, cmd, who, &TitleChange::Reset)
    }

    #[orewyn::command("title <targets:players> title <component:text>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn title(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: &[PlayerHandle],
        component: &str,
    ) -> Result<(), Error> {
        let change = TitleChange::Title(ctx.parse_text(component)?);
        title_said(ctx, cmd, who, &change)
    }

    #[orewyn::command("title <targets:players> subtitle <component:text>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn subtitle(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: &[PlayerHandle],
        component: &str,
    ) -> Result<(), Error> {
        let change = TitleChange::Subtitle(ctx.parse_text(component)?);
        title_said(ctx, cmd, who, &change)
    }

    #[orewyn::command("title <targets:players> actionbar <component:text>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn actionbar(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: &[PlayerHandle],
        component: &str,
    ) -> Result<(), Error> {
        let change = TitleChange::ActionBar(ctx.parse_text(component)?);
        title_said(ctx, cmd, who, &change)
    }

    #[orewyn::command(
        "title <targets:players> times <fade-in:duration> <stay:duration> <fade-out:duration>",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn times(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: &[PlayerHandle],
        fade_in: Duration,
        stay: Duration,
        fade_out: Duration,
    ) -> Result<(), Error> {
        let times = [fade_in, stay, fade_out].map(ticks);
        title_said(ctx, cmd, who, &TitleChange::Times(times))
    }
}

/// `/recipe`.
#[orewyn::plugin(id = "fallow:commands/recipe")]
pub(crate) struct RecipeCommand;

fn recipes(
    ctx: &mut Ctx,
    cmd: &Command,
    who: &[PlayerHandle],
    give: bool,
    recipe: &str,
) -> Result<(), Error> {
    for change in change_recipes(ctx, who, give, recipe)? {
        if change.count == 0 {
            cmd.reply(ctx, change.said);
        } else {
            cmd.succeed(ctx, change.said);
        }
    }
    Ok(())
}

#[orewyn::handlers(id = "fallow:commands/recipe")]
impl RecipeCommand {
    /// Gives or takes recipes of the recipe book
    #[orewyn::command("recipe give <targets:players> <recipe:word>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn give(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: &[PlayerHandle],
        recipe: &str,
    ) -> Result<(), Error> {
        recipes(ctx, cmd, who, true, recipe)
    }

    #[orewyn::command("recipe take <targets:players> <recipe:word>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn take(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: &[PlayerHandle],
        recipe: &str,
    ) -> Result<(), Error> {
        recipes(ctx, cmd, who, false, recipe)
    }
}

/// `/dialog`.
#[orewyn::plugin(id = "fallow:commands/dialog")]
pub(crate) struct DialogCommand;

fn dialogs(
    ctx: &mut Ctx,
    cmd: &Command,
    who: &[PlayerHandle],
    dialog: Option<&str>,
) -> Result<(), Error> {
    for said in change_dialog(ctx, who, dialog)? {
        cmd.reply(ctx, said);
    }
    Ok(())
}

#[orewyn::handlers(id = "fallow:commands/dialog")]
impl DialogCommand {
    /// Shows or closes a dialog
    #[orewyn::command("dialog show <targets:players> <dialog:word>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn show(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: &[PlayerHandle],
        dialog: &str,
    ) -> Result<(), Error> {
        dialogs(ctx, cmd, who, Some(dialog))
    }

    #[orewyn::command("dialog clear <targets:players>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn clear(&mut self, ctx: &mut Ctx, cmd: &Command, who: &[PlayerHandle]) -> Result<(), Error> {
        dialogs(ctx, cmd, who, None)
    }
}
