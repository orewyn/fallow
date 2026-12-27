//! `/team` and `/teammsg`.

use fallow_commands::{TeamAnswer, TeamSetting, TeamStore, leave_team};
use orewyn::cmd::Entity;
use orewyn::prelude::*;

/// `/team`.
#[orewyn::plugin(id = "fallow:commands/team")]
#[derive(Default)]
pub(crate) struct TeamCommand {
    teams: TeamStore,
}

fn answered(ctx: &mut Ctx, cmd: &Command, answer: TeamAnswer) {
    cmd.set_result(ctx, answer.result);
    cmd.succeed(ctx, answer.said);
}

/// An answer to a question, which other operators do not hear of.
fn told(ctx: &mut Ctx, cmd: &Command, answer: TeamAnswer) {
    cmd.set_result(ctx, answer.result);
    cmd.reply(ctx, answer.said);
}

fn executor(cmd: &Command) -> Result<Entity, Error> {
    cmd.executor()
        .cloned()
        .ok_or_else(|| Error::new("An entity is required to run this command here"))
}

impl TeamCommand {
    fn change(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        setting: TeamSetting<'_>,
    ) -> Result<(), Error> {
        let answer = self.teams.modify(ctx, team, setting)?;
        answered(ctx, cmd, answer);
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "a command takes its entities by value"
)]
#[orewyn::handlers(id = "fallow:commands/team")]
impl TeamCommand {
    /// Makes teams and changes them
    #[orewyn::command("team add <team:word> [name:component]", level = 2)]
    fn add(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        name: Option<&str>,
    ) -> Result<(), Error> {
        let answer = self.teams.add(ctx, team, name)?;
        answered(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command("team remove <team:word>", level = 2)]
    fn remove(&mut self, ctx: &mut Ctx, cmd: &Command, team: &str) -> Result<(), Error> {
        let answer = self.teams.remove(ctx, team)?;
        answered(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command("team join <team:word> [members:entities]", level = 2)]
    fn join(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        members: Option<Vec<Entity>>,
    ) -> Result<(), Error> {
        let members = match members {
            Some(members) => members,
            None => Vec::from([executor(cmd)?]),
        };
        let answer = self.teams.join(ctx, team, &members)?;
        answered(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command("team leave <members:entities>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn leave(&mut self, ctx: &mut Ctx, cmd: &Command, members: Vec<Entity>) -> Result<(), Error> {
        let answer = leave_team(ctx, &members)?;
        answered(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command("team empty <team:word>", level = 2)]
    fn empty(&mut self, ctx: &mut Ctx, cmd: &Command, team: &str) -> Result<(), Error> {
        let answer = self.teams.empty(ctx, team)?;
        answered(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command("team list [team:word]", level = 2)]
    fn list(&mut self, ctx: &mut Ctx, cmd: &Command, team: Option<&str>) -> Result<(), Error> {
        let answer = match team {
            Some(team) => self.teams.list_members(ctx, team)?,
            None => self.teams.list(ctx)?,
        };
        told(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command("team modify <team:word> displayName <name:component>", level = 2)]
    fn title(&mut self, ctx: &mut Ctx, cmd: &Command, team: &str, name: &str) -> Result<(), Error> {
        self.change(ctx, cmd, team, TeamSetting::Title(name))
    }

    #[orewyn::command("team modify <team:word> prefix <prefix:component>", level = 2)]
    fn prefix(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        prefix: &str,
    ) -> Result<(), Error> {
        self.change(ctx, cmd, team, TeamSetting::Prefix(prefix))
    }

    #[orewyn::command("team modify <team:word> suffix <suffix:component>", level = 2)]
    fn suffix(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        suffix: &str,
    ) -> Result<(), Error> {
        self.change(ctx, cmd, team, TeamSetting::Suffix(suffix))
    }

    #[orewyn::command(
        "team modify <team:word> color \
         <color:reset|black|dark_blue|dark_green|dark_aqua|dark_red|dark_purple|gold|gray|\
         dark_gray|blue|green|aqua|red|light_purple|yellow|white>",
        level = 2
    )]
    fn color(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        color: &str,
    ) -> Result<(), Error> {
        self.change(ctx, cmd, team, TeamSetting::Color(color))
    }

    #[orewyn::command("team modify <team:word> friendlyFire <allowed:bool>", level = 2)]
    fn friendly_fire(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        allowed: bool,
    ) -> Result<(), Error> {
        self.change(ctx, cmd, team, TeamSetting::FriendlyFire(allowed))
    }

    #[orewyn::command(
        "team modify <team:word> seeFriendlyInvisibles <allowed:bool>",
        level = 2
    )]
    fn see_invisible(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        allowed: bool,
    ) -> Result<(), Error> {
        self.change(ctx, cmd, team, TeamSetting::SeeInvisible(allowed))
    }

    #[orewyn::command(
        "team modify <team:word> nametagVisibility \
         <value:never|hideForOtherTeams|hideForOwnTeam|always>",
        level = 2
    )]
    fn name_tags(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        value: &str,
    ) -> Result<(), Error> {
        self.change(ctx, cmd, team, TeamSetting::NameTags(value))
    }

    #[orewyn::command(
        "team modify <team:word> collisionRule <value:always|never|pushOtherTeams|pushOwnTeam>",
        level = 2
    )]
    fn collision(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        value: &str,
    ) -> Result<(), Error> {
        self.change(ctx, cmd, team, TeamSetting::Collision(value))
    }
}

/// `/teammsg`, also `/tm`.
#[orewyn::plugin(id = "fallow:commands/teammsg")]
#[derive(Default)]
pub(crate) struct TeamMsgCommand {
    teams: TeamStore,
}

#[orewyn::handlers(id = "fallow:commands/teammsg")]
impl TeamMsgCommand {
    /// Says something to your team
    #[orewyn::command("teammsg <message:message>", alias = "tm")]
    fn teammsg(&mut self, ctx: &mut Ctx, cmd: &Command, message: &str) -> Result<(), Error> {
        let sender = executor(cmd)?;
        let heard = self.teams.message(ctx, &sender, message)?;
        cmd.set_result(ctx, i32::try_from(heard).unwrap_or(i32::MAX));
        Ok(())
    }
}
