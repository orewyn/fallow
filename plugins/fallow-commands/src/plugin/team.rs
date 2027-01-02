//! `/team`.

use fallow_commands::{Picked, TeamAnswer, TeamSetting, TeamStore, leave_team};
use orewyn::prelude::*;

use super::players::executor;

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

    #[orewyn::command("team join <team:word> [members:score_holders]", level = 2)]
    fn join(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        members: Option<Vec<String>>,
    ) -> Result<(), Error> {
        let members = match members {
            Some(holders) => named(&holders),
            None => Vec::from([Picked::of(ctx, &executor(cmd)?)?]),
        };
        let answer = self.teams.join(ctx, team, &members)?;
        answered(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command("team leave <members:score_holders>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn leave(&mut self, ctx: &mut Ctx, cmd: &Command, members: Vec<String>) -> Result<(), Error> {
        let answer = leave_team(ctx, &named(&members))?;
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

    #[orewyn::command("team modify <team:word> displayName <value:component>", level = 2)]
    fn display_name(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        value: &str,
    ) -> Result<(), Error> {
        self.modify(ctx, cmd, team, TeamSetting::Title(value))
    }

    #[orewyn::command("team modify <team:word> prefix <value:component>", level = 2)]
    fn prefix(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        value: &str,
    ) -> Result<(), Error> {
        self.modify(ctx, cmd, team, TeamSetting::Prefix(value))
    }

    #[orewyn::command("team modify <team:word> suffix <value:component>", level = 2)]
    fn suffix(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        value: &str,
    ) -> Result<(), Error> {
        self.modify(ctx, cmd, team, TeamSetting::Suffix(value))
    }

    #[orewyn::command(
        "team modify <team:word> color <value:reset|black|dark_blue|dark_green|dark_aqua|dark_red|dark_purple|gold|gray|dark_gray|blue|green|aqua|red|light_purple|yellow|white>",
        level = 2
    )]
    fn color(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        value: &str,
    ) -> Result<(), Error> {
        self.modify(ctx, cmd, team, TeamSetting::parse("color", value)?)
    }

    #[orewyn::command("team modify <team:word> friendlyFire <allowed:bool>", level = 2)]
    fn friendly_fire(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        allowed: bool,
    ) -> Result<(), Error> {
        self.modify(ctx, cmd, team, TeamSetting::FriendlyFire(allowed))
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
        self.modify(ctx, cmd, team, TeamSetting::SeeInvisible(allowed))
    }

    #[orewyn::command(
        "team modify <team:word> nametagVisibility <value:always|never|hideForOtherTeams|hideForOwnTeam>",
        level = 2
    )]
    fn name_tags(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        value: &str,
    ) -> Result<(), Error> {
        self.modify(
            ctx,
            cmd,
            team,
            TeamSetting::parse("nametagVisibility", value)?,
        )
    }

    #[orewyn::command(
        "team modify <team:word> deathMessageVisibility <value:always|never|hideForOtherTeams|hideForOwnTeam>",
        level = 2
    )]
    fn death_messages(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        team: &str,
        value: &str,
    ) -> Result<(), Error> {
        self.modify(
            ctx,
            cmd,
            team,
            TeamSetting::parse("deathMessageVisibility", value)?,
        )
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
        self.modify(ctx, cmd, team, TeamSetting::parse("collisionRule", value)?)
    }
}

impl TeamCommand {
    fn modify(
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

/// The holders that the instance read from a command, which a message calls by name.
fn named(holders: &[String]) -> Vec<Picked> {
    holders.iter().map(|holder| Picked::named(holder)).collect()
}
