//! The entities of one `/spreadplayers`: which position each takes, and how it is moved.

use orewyn::Uuid;
use orewyn::cmd::Entity;
use orewyn::nbt_data::{DataTarget, Tag};
use orewyn::prelude::*;

/// How an entity is moved.
#[derive(Debug)]
enum Mover {
    /// A player, who keeps their look.
    Player(PlayerHandle),
    /// Anything else, with the rotation that it keeps, once that is read.
    Other {
        uuid: Uuid,
        ticket: Ticket,
        look: Option<Rotation>,
    },
}

#[derive(Debug)]
pub(super) struct Targets {
    movers: Vec<Mover>,
    /// The position of each mover.
    taken: Vec<usize>,
    positions: usize,
}

/// The yaw and pitch of the data `Rotation`.
fn rotation(values: &[Tag]) -> Rotation {
    let angles = match values.first() {
        Some(Tag::List(list)) => list.as_slice(),
        _ => &[],
    };
    let angle = |at: usize| match angles.get(at) {
        Some(&Tag::Float(angle)) => angle,
        _ => 0.0,
    };
    Rotation::new(angle(0), angle(1))
}

impl Targets {
    /// With `teams`, the players of a team share a position, and so does everything that has
    /// no team: players without one and, as in vanilla, everything that is no player.
    pub(super) fn new(ctx: &mut Ctx, targets: &[Entity], teams: bool) -> Result<Self, Error> {
        let mut movers = Vec::with_capacity(targets.len());
        let mut taken = Vec::with_capacity(targets.len());
        let mut shared: Vec<Option<String>> = Vec::new();
        for (index, target) in targets.iter().enumerate() {
            let position = if teams {
                let team = match target.player {
                    Some(player) => {
                        let name = ctx.player_name(player)?;
                        ctx.team_of(&name)?
                    }
                    None => None,
                };
                shared.iter().position(|t| *t == team).unwrap_or_else(|| {
                    shared.push(team);
                    shared.len() - 1
                })
            } else {
                index
            };
            taken.push(position);
            movers.push(match target.player {
                Some(player) => Mover::Player(player),
                None => Mover::Other {
                    uuid: target.uuid,
                    ticket: ctx.fetch_data(DataTarget::Entity(target.uuid), "Rotation")?,
                    look: None,
                },
            });
        }
        let positions = if teams { shared.len() } else { targets.len() };
        Ok(Self {
            movers,
            taken,
            positions,
        })
    }

    pub(super) const fn positions(&self) -> usize {
        self.positions
    }

    pub(super) fn taken(&self) -> &[usize] {
        &self.taken
    }

    /// Whether a rotation is still to be read.
    pub(super) fn waits(&self) -> bool {
        self.movers
            .iter()
            .any(|m| matches!(m, Mover::Other { look: None, .. }))
    }

    pub(super) fn answer(&mut self, reply: &Answer<Vec<Tag>>) -> bool {
        for mover in &mut self.movers {
            if let Mover::Other { ticket, look, .. } = mover
                && *ticket == reply.ticket
            {
                // An entity that is gone answers with nothing, and its move does nothing.
                let values = reply.result.as_deref().unwrap_or_default();
                *look = Some(rotation(values));
                return true;
            }
        }
        false
    }

    pub(super) fn send(
        &self,
        ctx: &mut Ctx,
        world: WorldHandle,
        spots: &[Vec3],
    ) -> Result<(), Error> {
        for (mover, &at) in self.movers.iter().zip(&self.taken) {
            match mover {
                // A player who left since is not moved.
                &Mover::Player(player) => drop(ctx.move_player_to(player, world, spots[at])),
                Mover::Other { uuid, look, .. } => {
                    ctx.teleport_any(
                        *uuid,
                        world,
                        spots[at],
                        look.unwrap_or(Rotation::new(0.0, 0.0)),
                    )?;
                }
            }
        }
        Ok(())
    }
}
