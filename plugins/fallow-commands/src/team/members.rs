//! Who is in a team: `join`, `leave`, `empty`, `list` and `/teammsg`.

use alloc::format;

use orewyn::Uuid;
use orewyn::cmd::Entity;
use orewyn::message::{MessageLine, MessageType};
use orewyn::prelude::*;

use super::{TeamAnswer, TeamStore, shown};
use crate::score::Picked;
use crate::talk::show_message;

impl TeamStore {
    /// `join <team> [members]`.
    ///
    /// # Errors
    ///
    /// When there is no such team.
    pub fn join(
        &mut self,
        ctx: &mut Ctx,
        name: &str,
        members: &[Entity],
    ) -> Result<TeamAnswer, Error> {
        let team = self.team(ctx, name)?;
        let mut last = String::new();
        for member in members {
            let Picked { holder, called } = Picked::of(ctx, member)?;
            ctx.add_team_member(name, &holder)?;
            last = called;
        }
        let who = match members.len() {
            1 => last,
            several => format!("{several} members"),
        };
        let said = text!("Added {who} to team ").then(shown(name, &team));
        Ok(TeamAnswer::new(said, members.len()))
    }

    /// `empty <team>`.
    ///
    /// # Errors
    ///
    /// When there is no such team or nobody is in it.
    pub fn empty(&mut self, ctx: &mut Ctx, name: &str) -> Result<TeamAnswer, Error> {
        let team = self.team(ctx, name)?;
        let members = ctx.team_members(name)?;
        if members.is_empty() {
            let why = "Nothing changed. That team is already empty";
            return Err(Error::new(why));
        }
        for member in &members {
            ctx.remove_team_member(member)?;
        }
        let count = members.len();
        let said = text!("Removed {count} member(s) from team ").then(shown(name, &team));
        Ok(TeamAnswer::new(said, count))
    }

    /// `list`.
    ///
    /// # Errors
    ///
    /// When a permission is missing.
    pub fn list(&mut self, ctx: &Ctx) -> Result<TeamAnswer, Error> {
        let teams = self.teams(ctx)?;
        let count = teams.len();
        if count == 0 {
            return Ok(TeamAnswer::new(text!("There are no teams"), 0));
        }
        let mut said = text!("There are {count} team(s): ");
        for (i, (name, team)) in teams.iter().enumerate() {
            if i > 0 {
                said = said.then(text!(", "));
            }
            said = said.then(shown(name, team));
        }
        Ok(TeamAnswer::new(said, count))
    }

    /// `list <team>`.
    ///
    /// # Errors
    ///
    /// When there is no such team.
    pub fn list_members(&mut self, ctx: &Ctx, name: &str) -> Result<TeamAnswer, Error> {
        let team = self.team(ctx, name)?;
        let members = ctx.team_members(name)?;
        let count = members.len();
        let shown = shown(name, &team);
        let said = if count == 0 {
            text!("There are no members on team ").then(shown)
        } else {
            let names = members.join(", ");
            text!("Team ")
                .then(shown)
                .then(text!(" has {count} member(s): {names}"))
        };
        Ok(TeamAnswer::new(said, count))
    }

    /// `/teammsg <message>` from `sender`: the players of its team who are online hear it.
    /// The number is how many.
    ///
    /// # Errors
    ///
    /// When the sender is in no team.
    pub fn message(
        &mut self,
        ctx: &mut Ctx,
        sender: &Entity,
        typed: Option<Uuid>,
        message: &str,
    ) -> Result<usize, Error> {
        let Picked {
            holder: held,
            called,
        } = Picked::of(ctx, sender)?;
        let no_team = || Error::new("You must be on a team to message your team");
        let name = ctx.team_of(&held)?.ok_or_else(no_team)?;
        let team = shown(&name, &self.team(ctx, &name)?);
        let members = ctx.team_members(&name)?;
        let called = Text::plain(called);
        let mut heard = 0;
        for player in ctx.online_players()? {
            let listener = ctx.player_name(player)?;
            if members.binary_search(&listener).is_err() {
                continue;
            }
            let kind = if sender.player == Some(player) {
                MessageType::TeamOutgoing
            } else {
                MessageType::TeamIncoming
            };
            let line = MessageLine {
                kind,
                name: &called,
                target: Some(&team),
                text: message,
            };
            show_message(ctx, player, typed, &line)?;
            heard += 1;
        }
        Ok(heard)
    }
}

/// `leave <members>`.
///
/// # Errors
///
/// When a permission is missing.
pub fn leave_team(ctx: &mut Ctx, members: &[Entity]) -> Result<TeamAnswer, Error> {
    let mut last = String::new();
    for member in members {
        let Picked {
            holder: held,
            called,
        } = Picked::of(ctx, member)?;
        ctx.remove_team_member(&held)?;
        last = called;
    }
    let who = match members.len() {
        1 => last,
        several => format!("{several} members"),
    };
    let said = text!("Removed {who} from any team");
    Ok(TeamAnswer::new(said, members.len()))
}
