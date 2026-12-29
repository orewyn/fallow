//! `/advancement`.

use fallow_commands::{
    AdvancementAction, AdvancementScope, Said, change_advancements, change_criterion,
};
use orewyn::prelude::*;

/// `/advancement`.
#[orewyn::plugin(id = "fallow:commands/advancement")]
pub(crate) struct AdvancementCommand;

fn action(word: &str) -> AdvancementAction {
    match word {
        "revoke" => AdvancementAction::Revoke,
        _ => AdvancementAction::Grant,
    }
}

fn say(ctx: &mut Ctx, cmd: &Command, said: Said) {
    cmd.set_result(ctx, said.result);
    cmd.succeed(ctx, said.said);
}

/// The criteria of the advancement that the line names.
fn criteria_of(ctx: &Ctx, line: &str) -> Vec<String> {
    let mut words = line.split_whitespace().skip_while(|w| *w != "only").skip(1);
    let Some(id) = words.next() else {
        return Vec::new();
    };
    let all = ctx.advancements().unwrap_or_default();
    all.into_iter()
        .find(|a| a.id == id || a.id.strip_prefix("minecraft:") == Some(id))
        .map(|a| a.criteria)
        .unwrap_or_default()
}

fn ids(ctx: &Ctx) -> Vec<String> {
    let all = ctx.advancements().unwrap_or_default();
    all.into_iter().map(|a| a.id).collect()
}

#[orewyn::handlers(id = "fallow:commands/advancement")]
impl AdvancementCommand {
    /// Grants or revokes an advancement or one of its criteria
    #[orewyn::command(
        "advancement <action:grant|revoke> <targets:players> only <advancement:id> [criterion:text]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn only(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        verb: &str,
        who: &[PlayerHandle],
        id: &str,
        criterion: Option<&str>,
    ) -> Result<(), Error> {
        let said = match criterion {
            Some(one) => change_criterion(ctx, action(verb), who, id, one)?,
            None => change_advancements(ctx, action(verb), who, AdvancementScope::Only(id))?,
        };
        say(ctx, cmd, said);
        Ok(())
    }

    /// Grants or revokes a part of a tree of advancements
    #[orewyn::command(
        "advancement <action:grant|revoke> <targets:players> <part:from|through|until> \
         <advancement:id>",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn part(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        verb: &str,
        who: &[PlayerHandle],
        part: &str,
        id: &str,
    ) -> Result<(), Error> {
        let scope = match part {
            "from" => AdvancementScope::From(id),
            "through" => AdvancementScope::Through(id),
            _ => AdvancementScope::Until(id),
        };
        let said = change_advancements(ctx, action(verb), who, scope)?;
        say(ctx, cmd, said);
        Ok(())
    }

    /// Grants or revokes every advancement
    #[orewyn::command(
        "advancement <action:grant|revoke> <targets:players> everything",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn everything(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        verb: &str,
        who: &[PlayerHandle],
    ) -> Result<(), Error> {
        let scope = AdvancementScope::Everything;
        let said = change_advancements(ctx, action(verb), who, scope)?;
        say(ctx, cmd, said);
        Ok(())
    }

    #[orewyn::suggests(
        "advancement <action:grant|revoke> <targets:players> only <advancement:id> [criterion:text]",
        "advancement"
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn one(&mut self, ctx: &mut Ctx, _at: &PlayerCommandSuggest) -> Vec<String> {
        ids(ctx)
    }

    #[orewyn::suggests(
        "advancement <action:grant|revoke> <targets:players> <part:from|through|until> \
         <advancement:id>",
        "advancement"
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn top(&mut self, ctx: &mut Ctx, _at: &PlayerCommandSuggest) -> Vec<String> {
        ids(ctx)
    }

    #[orewyn::suggests(
        "advancement <action:grant|revoke> <targets:players> only <advancement:id> [criterion:text]",
        "criterion"
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn criterion(&mut self, ctx: &mut Ctx, at: &PlayerCommandSuggest) -> Vec<String> {
        criteria_of(ctx, &at.line)
    }
}
