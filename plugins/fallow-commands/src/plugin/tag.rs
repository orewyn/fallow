//! `/tag`.

use fallow_commands::{TagChange, change_tag, list_tags};
use orewyn::cmd::Entity;
use orewyn::prelude::*;

use super::holders::{changed, told};

/// `/tag`.
#[orewyn::plugin(id = "fallow:commands/tag")]
pub(crate) struct TagCommand;

#[orewyn::handlers(id = "fallow:commands/tag")]
impl TagCommand {
    /// Adds a tag
    #[orewyn::command("tag <targets:entities> add <name:word>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn add(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        targets: Vec<Entity>,
        name: &str,
    ) -> Result<(), Error> {
        let answer = change_tag(ctx, &targets, TagChange::Add, name)?;
        changed(ctx, cmd, answer);
        Ok(())
    }

    /// Removes a tag
    #[orewyn::command("tag <targets:entities> remove <name:word>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn remove(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        targets: Vec<Entity>,
        name: &str,
    ) -> Result<(), Error> {
        let answer = change_tag(ctx, &targets, TagChange::Remove, name)?;
        changed(ctx, cmd, answer);
        Ok(())
    }

    /// Lists the tags
    #[orewyn::command("tag <targets:entities> list", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn list(&mut self, ctx: &mut Ctx, cmd: &Command, targets: Vec<Entity>) -> Result<(), Error> {
        let answer = list_tags(ctx, &targets)?;
        told(ctx, cmd, answer);
        Ok(())
    }
}
