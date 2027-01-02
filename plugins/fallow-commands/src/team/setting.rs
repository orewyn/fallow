//! `/team modify`.

use alloc::format;

use orewyn::prelude::*;
use orewyn::scoreboard::{Team, Who};

use super::{TeamAnswer, TeamStore, shown};
use crate::common::{COLORS, set_or_refuse};

/// One option of `/team modify`.
#[derive(Debug, Clone, Copy)]
pub enum TeamSetting<'a> {
    /// `displayName <component>`.
    Title(&'a str),
    /// `prefix <component>`.
    Prefix(&'a str),
    /// `suffix <component>`.
    Suffix(&'a str),
    /// `color <color>`, empty for `reset`.
    Color(&'a str),
    /// `friendlyFire <bool>`.
    FriendlyFire(bool),
    /// `seeFriendlyInvisibles <bool>`.
    SeeInvisible(bool),
    /// `nametagVisibility <value>`: who sees the tags.
    NameTags(Who),
    /// `deathMessageVisibility <value>`: who hears of the members' deaths.
    DeathMessages(Who),
    /// `collisionRule <value>`: whom the members push.
    Collision(Who),
}

impl<'a> TeamSetting<'a> {
    /// Reads an option and its value as vanilla writes them.
    ///
    /// # Errors
    ///
    /// When there is no such option, or it takes no such value.
    pub fn parse(option: &str, value: &'a str) -> Result<Self, Error> {
        let wrong = || Error::from(format!("Incorrect argument for command: {option} {value}"));
        let flag = || value.parse::<bool>().map_err(|_| wrong());
        Ok(match option {
            "displayName" => Self::Title(value),
            "prefix" => Self::Prefix(value),
            "suffix" => Self::Suffix(value),
            "color" if value == "reset" => Self::Color(""),
            "color" if COLORS.contains(&value) => Self::Color(value),
            "friendlyFire" => Self::FriendlyFire(flag()?),
            "seeFriendlyInvisibles" => Self::SeeInvisible(flag()?),
            "nametagVisibility" => Self::NameTags(visibility(value).ok_or_else(wrong)?),
            "deathMessageVisibility" => Self::DeathMessages(visibility(value).ok_or_else(wrong)?),
            "collisionRule" => Self::Collision(match value {
                "always" => Who::Everyone,
                "never" => Who::Nobody,
                "pushOtherTeams" => Who::OtherTeams,
                "pushOwnTeam" => Who::OwnTeam,
                _ => return Err(wrong()),
            }),
            _ => return Err(wrong()),
        })
    }
}

/// Who a value of `nametagVisibility` or `deathMessageVisibility` means.
fn visibility(value: &str) -> Option<Who> {
    Some(match value {
        "always" => Who::Everyone,
        "never" => Who::Nobody,
        "hideForOtherTeams" => Who::OwnTeam,
        "hideForOwnTeam" => Who::OtherTeams,
        _ => return None,
    })
}

/// Vanilla's name of a visibility.
fn visibility_name(who: Who) -> &'static str {
    match who {
        Who::Everyone => "Always",
        Who::Nobody => "Never",
        Who::OwnTeam => "Hide for other teams",
        _ => "Hide for own team",
    }
}

/// Vanilla's name of a value of `collisionRule`.
fn collision(who: Who) -> &'static str {
    match who {
        Who::Everyone => "Always",
        Who::Nobody => "Never",
        Who::OtherTeams => "Push other teams",
        _ => "Push own team",
    }
}

fn color(team: &mut Team, name: &str, value: &str) -> Result<Text, Error> {
    let to = if value == "reset" { "" } else { value };
    set_or_refuse(
        &mut team.color,
        to.into(),
        "That team already has that color",
    )?;
    Ok(if value.is_empty() {
        text!("Cleared the color for team ").then(shown(name, team))
    } else {
        text!("Updated the color for team ")
            .then(shown(name, team))
            .then(text!(" to {value}"))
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
            set_or_refuse(&mut team.title, Some(text), why)?;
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
            set_or_refuse(&mut team.friendly_fire, on, &why)?;
            of(team, done, "")
        }
        TeamSetting::SeeInvisible(on) => {
            let (can, after) = if on {
                ("can already", " can now see invisible teammates")
            } else {
                ("already can't", " can no longer see invisible teammates")
            };
            let why = format!("That team {can} see invisible teammates");
            set_or_refuse(&mut team.see_invisible, on, &why)?;
            of(team, "Team ", after)
        }
        TeamSetting::NameTags(who) => {
            let said = visibility_name(who);
            let why = "Nametag visibility is already that value";
            set_or_refuse(&mut team.name_tags, who, why)?;
            let after = format!(" is now \"{said}\"");
            of(team, "Nametag visibility for team ", &after)
        }
        TeamSetting::DeathMessages(who) => {
            let said = visibility_name(who);
            let why = "Death message visibility is already that value";
            set_or_refuse(&mut team.death_messages, who, why)?;
            let after = format!(" is now \"{said}\"");
            of(team, "Death message visibility for team ", &after)
        }
        TeamSetting::Collision(who) => {
            let said = collision(who);
            let why = "Collision rule is already that value";
            set_or_refuse(&mut team.collision, who, why)?;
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
