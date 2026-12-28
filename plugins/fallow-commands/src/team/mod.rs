//! `/team`, with vanilla's messages. The teams are those of the instance: the store here
//! holds no second board, only what the instance does not give back yet.

mod members;
mod setting;

use alloc::collections::BTreeMap;
use alloc::format;

use orewyn::prelude::*;
use orewyn::scoreboard::{Team, TeamInfo};

pub use members::leave_team;
pub use setting::TeamSetting;

/// The most teams that the instance holds.
const MOST: usize = 256;

/// What a command says and its number, which `execute store` reads.
#[derive(Debug, Clone)]
pub struct TeamAnswer {
    /// The message.
    pub said: Text,
    /// The number.
    pub result: i32,
}

impl TeamAnswer {
    pub(crate) fn new(said: Text, count: usize) -> Self {
        let result = i32::try_from(count).unwrap_or(i32::MAX);
        Self { said, result }
    }
}

/// A team as this plugin last wrote it.
#[derive(Debug)]
struct Written {
    /// `None` when it removed the team.
    team: Option<Team>,
    /// The tick of the write.
    tick: u64,
}

/// The teams of the instance, as `/team` reads and changes them.
///
/// The instance applies a change after the tick, and gives texts back without their
/// colours. So the store keeps what it last wrote: in the same tick it stands for the
/// instance's answer, so a function can add a team and then change it, and later it
/// gives a text its colours back while the words are still the same.
#[derive(Debug, Default)]
pub struct TeamStore {
    written: BTreeMap<String, Written>,
}

impl TeamStore {
    /// Every team, by name.
    ///
    /// # Errors
    ///
    /// When a permission is missing.
    pub(crate) fn teams(&mut self, ctx: &Ctx) -> Result<BTreeMap<String, Team>, Error> {
        let tick = ctx.tick();
        let mut teams: BTreeMap<String, Team> =
            ctx.instance_teams()?.into_iter().map(read).collect();
        self.written
            .retain(|_, written| written.team.is_some() || written.tick == tick);
        for (name, written) in &self.written {
            match &written.team {
                Some(team) if written.tick == tick => {
                    teams.insert(name.clone(), team.clone());
                }
                None => {
                    teams.remove(name);
                }
                Some(team) => {
                    if let Some(now) = teams.get_mut(name) {
                        recolor(now, team);
                    }
                }
            }
        }
        Ok(teams)
    }

    /// The team `name`.
    ///
    /// # Errors
    ///
    /// When there is no such team, or a permission is missing.
    pub(crate) fn team(&mut self, ctx: &Ctx, name: &str) -> Result<Team, Error> {
        self.teams(ctx)?
            .remove(name)
            .ok_or_else(|| Error::from(format!("Unknown team '{name}'")))
    }

    fn write(&mut self, ctx: &mut Ctx, name: &str, team: Team) -> Result<(), Error> {
        ctx.set_instance_team(name, &team)?;
        let tick = ctx.tick();
        let team = Some(team);
        self.written.insert(name.into(), Written { team, tick });
        Ok(())
    }

    /// `add <team> [displayName]`, where `title` is a text component.
    ///
    /// # Errors
    ///
    /// When the team is there, the instance is full, or `name` or `title` is not allowed.
    pub fn add(
        &mut self,
        ctx: &mut Ctx,
        name: &str,
        title: Option<&str>,
    ) -> Result<TeamAnswer, Error> {
        let teams = self.teams(ctx)?;
        if teams.contains_key(name) {
            return Err(Error::new("A team already exists by that name"));
        }
        if teams.len() >= MOST {
            return Err(Error::from(format!(
                "The instance holds at most {MOST} teams"
            )));
        }
        let title = match title {
            Some(component) => ctx.parse_text(component)?,
            None => Text::plain(name),
        };
        let team = Team::new().title(title);
        let said = text!("Created team ").then(shown(name, &team));
        self.write(ctx, name, team)?;
        Ok(TeamAnswer::new(said, teams.len() + 1))
    }

    /// `remove <team>`.
    ///
    /// # Errors
    ///
    /// When there is no such team.
    pub fn remove(&mut self, ctx: &mut Ctx, name: &str) -> Result<TeamAnswer, Error> {
        let mut teams = self.teams(ctx)?;
        let team = teams
            .remove(name)
            .ok_or_else(|| Error::from(format!("Unknown team '{name}'")))?;
        ctx.remove_instance_team(name)?;
        let tick = ctx.tick();
        self.written
            .insert(name.into(), Written { team: None, tick });
        let said = text!("Removed team ").then(shown(name, &team));
        Ok(TeamAnswer::new(said, teams.len()))
    }
}

/// The team that the instance lists, with its name.
fn read(info: TeamInfo) -> (String, Team) {
    let team = Team {
        title: Some(Text::plain(info.title)),
        prefix: Text::plain(info.prefix),
        suffix: Text::plain(info.suffix),
        color: info.color,
        friendly_fire: info.friendly_fire,
        see_invisible: info.see_invisible,
        name_tags: info.name_tags,
        collision: info.collision,
    };
    (info.name, team)
}

/// Gives each text of `now` the style that it was written with, when its words are the same.
fn recolor(now: &mut Team, written: &Team) {
    let same = |now: &Text, was: &Text| now.plain_text() == was.plain_text();
    if let (Some(now), Some(was)) = (&mut now.title, &written.title)
        && same(now, was)
    {
        now.clone_from(was);
    }
    for (now, was) in [
        (&mut now.prefix, &written.prefix),
        (&mut now.suffix, &written.suffix),
    ] {
        if same(now, was) {
            now.clone_from(was);
        }
    }
}

/// The team as vanilla names it in a message: its display name in brackets, in its colour.
pub(crate) fn shown(name: &str, team: &Team) -> Text {
    let title = team.title.clone().unwrap_or_else(|| Text::plain(name));
    let shown = text!("[").then(title).then(text!("]"));
    if team.color.is_empty() {
        shown
    } else {
        shown.color(&team.color)
    }
}
