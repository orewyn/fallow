//! What a player leads, passed on to a mob or a boat, and what a happy ghast carries.
//!
//! As vanilla's `Entity.interact` and `Leashable`: a sneaking player who uses a mob or a boat
//! passes on to it what they lead. A decision changes nothing, so [`Leads::used`] only says
//! whether the click is one, and [`Leads::tick`] moves the leashes.
//!
//! Boats, mounts and sniffers hang from a happy ghast by four leashes, which pull as springs.
//!
//! `ponytail:` the springs do not turn what hangs, and the ghast is not marked as holding
//! them, so a client draws one rope. Upgrade path: vanilla's angular momentum and its
//! metadata flag. The pull sees each end as the last tick left it, so it is a tick behind.

use alloc::collections::BTreeSet;

use orewyn::Uuid;
use orewyn::chunks::mobs::MobBatch;
use orewyn::entities::{Leash, LeashEnd};
use orewyn::prelude::*;

use crate::foods::Foods;
use crate::kinds::Kind;

mod springs;

/// The type of the happy ghast, which leads and carries.
pub(crate) const GHAST: &str = "happy_ghast";
/// The length at which the leash of a mob or boat breaks, and that of a happy ghast.
const SNAP: f32 = 12.0;
const GHAST_SNAP: f32 = 16.0;
/// The length from which the leash of a happy ghast pulls.
const GHAST_ELASTIC: f32 = 10.0;
/// How far from the clicked mob or boat the leashes of the player are looked for.
const AROUND: f64 = 32.0;
/// How far from a player the leashes are pulled: vanilla's simulation distance of 10 chunks.
const SIMULATED: f64 = 160.0;
/// The most clicks that wait for the tick.
const MOST: usize = 64;

/// Whether the entity of type `kind` can be on a leash, and so can hold one that is passed on.
fn leashable(kind: &str) -> bool {
    boat(kind)
        || kind == GHAST
        || Kind::of(kind).is_some_and(|k| k.mob_type(kind, &Foods::default()).leashes)
}

fn boat(kind: &str) -> bool {
    kind.ends_with("_boat") || kind.ends_with("_raft")
}

/// Whether what is of type `kind` hangs from a happy ghast by four leashes.
fn four(kind: &str) -> bool {
    boat(kind)
        || matches!(
            kind,
            "horse"
                | "donkey"
                | "mule"
                | "skeleton_horse"
                | "zombie_horse"
                | "camel"
                | "camel_husk"
                | "sniffer"
        )
}

/// The length at which the leash of `held` breaks.
fn snap(held: &LeashEnd) -> f32 {
    if held.kind == GHAST { GHAST_SNAP } else { SNAP }
}

/// The distance between the middles of two boxes.
fn apart(from: Vec3, from_height: f32, to: Vec3, to_height: f32) -> f64 {
    let up = to.y - from.y + f64::from(to_height - from_height) / 2.0;
    let (east, south) = (to.x - from.x, to.z - from.z);
    libm::sqrt(east * east + up * up + south * south)
}

/// A click that passes leashes on.
#[derive(Debug)]
struct Pass {
    player: Uuid,
    to: Uuid,
    held: Vec<Uuid>,
    /// Those that hang from `to` by four leashes.
    hung: Vec<Uuid>,
}

/// The leashes of a plugin that runs the mobs.
#[derive(Debug, Default)]
pub struct Leads {
    due: Vec<Pass>,
    /// The babies of the last batches, which take no leash from a click.
    babies: BTreeSet<u128>,
}

impl Leads {
    /// Notes which mobs of `batch` are babies.
    pub fn saw(&mut self, batch: &MobBatch) {
        for mob in &batch.mobs {
            if mob.baby {
                self.babies.insert(mob.id);
            } else {
                self.babies.remove(&mob.id);
            }
        }
    }

    /// Takes the click if it is one of a sneaking player who passes leashes on, which the
    /// caller then cancels.
    ///
    /// # Errors
    ///
    /// When the instance refuses a read, or a handle is stale.
    pub fn used(&mut self, ctx: &mut Ctx, used: &PlayerInteractEntity) -> Result<bool, Error> {
        let HitTarget::Entity(target) = &used.target else {
            return Ok(false);
        };
        if !ctx.stance(used.player)?.sneaking
            || ctx.game_mode(used.player)? == GameMode::Spectator
            || !leashable(&target.kind)
            || self.babies.contains(&target.uuid.0)
        {
            return Ok(false);
        }
        let mut online = ctx.players()?.into_iter();
        let Some(player) = online.find(|p| p.handle == used.player).map(|p| p.uuid) else {
            return Ok(false);
        };
        let world = ctx.world_of(used.player)?;
        let leashes = ctx.leashes_near(world, target.position, AROUND)?;
        let height = leashes
            .iter()
            .find(|l| l.holder.uuid == target.uuid)
            .map_or(0.0, |l| l.holder.height);
        #[allow(
            clippy::cast_possible_truncation,
            reason = "the height of a hit box is small"
        )]
        let height = height.max(target.height as f32);
        let near = |l: &&Leash| {
            l.holder.uuid == player
                && l.held.uuid != target.uuid
                && apart(l.held.position, l.held.height, target.position, height)
                    <= f64::from(snap(&l.held))
        };
        let mine: Vec<&Leash> = leashes.iter().filter(near).collect();
        if mine.is_empty() || self.due.len() >= MOST {
            return Ok(false);
        }
        if !self.due.iter().any(|p| p.to == target.uuid) {
            let hangs = |l: &&&Leash| target.kind == GHAST && four(&l.held.kind);
            self.due.push(Pass {
                player,
                to: target.uuid,
                held: mine.iter().map(|l| l.held.uuid).collect(),
                hung: mine.iter().filter(hangs).map(|l| l.held.uuid).collect(),
            });
        }
        Ok(true)
    }

    /// Moves the leashes of the clicks since the last tick, gives those of happy ghasts their
    /// lengths and pulls what hangs from one.
    ///
    /// # Errors
    ///
    /// When the instance refuses a change, or a handle is stale.
    pub fn tick(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        for pass in core::mem::take(&mut self.due) {
            for held in pass.held {
                if pass.hung.contains(&held) {
                    // Before the tie, so that the kernel never pulls it straight.
                    ctx.set_leash_lengths_any(held, pass.to, SNAP, None)?;
                }
                ctx.set_leash_any(held, pass.to, Some(pass.player))?;
            }
        }
        springs::pull(ctx)
    }
}
