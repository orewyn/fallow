//! `/team modify`.

use alloc::format;

use orewyn::prelude::*;
use orewyn::scoreboard::{Team, Who};

use super::{TeamAnswer, TeamStore, shown};

/// One option of `/team modify`, as typed.
#[derive(Debug, Clone, Copy)]
pub enum TeamSetting<'a> {
    /// `displayName <component>`.
    Title(&'a str),
    /// `prefix <component>`.
    Prefix(&'a str),
    /// `suffix <component>`.
    Suffix(&'a str),
    /// `color <color>`, with `reset` for none.
    Color(&'a str),
    /// `friendlyFire <bool>`.
    FriendlyFire(bool),
    /// `seeFriendlyInvisibles <bool>`.
    SeeInvisible(bool),
    /// `nametagVisibility <value>`.
    NameTags(&'a str),
    /// `collisionRule <value>`.
    Collision(&'a str),
}

fn unchanged(why: &str) -> Error {
    Error::from(format!("Nothing changed. {why}"))
}

/// Sets `field` to `to`, or fails as vanilla does when it is that already.
fn change<T: PartialEq>(field: &mut T, to: T, why: &str) -> Result<(), Error> {
    if *field == to {
        return Err(unchanged(why));
    }
    *field = to;
    Ok(())
}

/// Whom `nametagVisibility` shows the tags to, and vanilla's name of the value.
fn name_tags(value: &str) -> (Who, &'static str) {
    match value {
        "never" => (Who::Nobody, "Never"),
        "hideForOtherTeams" => (Who::OwnTeam, "Hide for other teams"),
        "hideForOwnTeam" => (Who::OtherTeams, "Hide for own team"),
        _ => (Who::Everyone, "Always"),
    }
}

/// Whom `collisionRule` lets members push, and vanilla's name of the value.
fn collision(value: &str) -> (Who, &'static str) {
    match value {
        "never" => (Who::Nobody, "Never"),
        "pushOtherTeams" => (Who::OtherTeams, "Push other teams"),
        "pushOwnTeam" => (Who::OwnTeam, "Push own team"),
        _ => (Who::Everyone, "Always"),
    }
}

fn color(team: &mut Team, name: &str, value: &str) -> Result<Text, Error> {
    let to = if value == "reset" { "" } else { value };
    change(
        &mut team.color,
        to.into(),
        "That team already has that color",
    )?;
    Ok(if to.is_empty() {
        text!("Cleared the color for team ").then(shown(name, team))
    } else {
        text!("Updated the color for team ")
            .then(shown(name, team))
            .then(text!(" to {to}"))
    })
}

/// Changes `team` and says so. `text` is the component of a setting that has one.
fn apply(team: &mut Team, name: &str, setting: TeamSetting<'_>, text: Text) -> Result<Text, Error> {
    let of = |team: &Team, before: &str, after: &str| {
        text!("{before}")
            .then(shown(name, team))
            .then(text!("{after}"))
    };
    Ok(match setting {
        TeamSetting::Title(_) => {
            let why = "That team already has that name";
            change(&mut team.title, Some(text), why)?;
            of(team, "Updated the name of team ", "")
        }
        TeamSetting::Prefix(_) => {
            team.prefix = text.clone();
            text!("Team prefix set to ").then(text)
        }
        TeamSetting::Suffix(_) => {
            team.suffix = text.clone();
            text!("Team suffix set to ").then(text)
        }
        TeamSetting::Color(value) => color(team, name, value)?,
        TeamSetting::FriendlyFire(on) => {
            let (is, done) = if on {
                ("enabled", "Enabled friendly fire for team ")
            } else {
                ("disabled", "Disabled friendly fire for team ")
            };
            let why = format!("Friendly fire is already {is} for that team");
            change(&mut team.friendly_fire, on, &why)?;
            of(team, done, "")
        }
        TeamSetting::SeeInvisible(on) => {
            let (can, after) = if on {
                ("can already", " can now see invisible teammates")
            } else {
                ("already can't", " can no longer see invisible teammates")
            };
            let why = format!("That team {can} see invisible teammates");
            change(&mut team.see_invisible, on, &why)?;
            of(team, "Team ", after)
        }
        TeamSetting::NameTags(value) => {
            let (who, said) = name_tags(value);
            let why = "Nametag visibility is already that value";
            change(&mut team.name_tags, who, why)?;
            let after = format!(" is now \"{said}\"");
            of(team, "Nametag visibility for team ", &after)
        }
        TeamSetting::Collision(value) => {
            let (who, said) = collision(value);
            let why = "Collision rule is already that value";
            change(&mut team.collision, who, why)?;
            let after = format!(" is now \"{said}\"");
            of(team, "Collision rule for team ", &after)
        }
    })
}

impl TeamStore {
    /// `modify <team> <option> <value>`.
    ///
    /// # Errors
    ///
    /// When there is no such team, the value is that already, or it is not allowed.
    pub fn modify(
        &mut self,
        ctx: &mut Ctx,
        name: &str,
        setting: TeamSetting<'_>,
    ) -> Result<TeamAnswer, Error> {
        let mut team = self.team(ctx, name)?;
        let text = match setting {
            TeamSetting::Title(component)
            | TeamSetting::Prefix(component)
            | TeamSetting::Suffix(component) => ctx.parse_text(component)?,
            _ => Text::plain(""),
        };
        let said = apply(&mut team, name, setting, text)?;
        self.write(ctx, name, team)?;
        Ok(TeamAnswer::new(said, 0))
    }
}
