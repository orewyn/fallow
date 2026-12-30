//! Taking the side of an owner, as vanilla does: a tamed mob that fights goes for whom its
//! owner hits and for who hits its owner. A mind sees no hits of others, so this reads the
//! whole batch before the minds choose.
//!
//! `ponytail:` only players and the mobs that they hit are foes. A mob that hurts the owner is
//! not, as orewyn does not say which it was (orewyn#2594).

use alloc::vec::Vec;
use orewyn::chunks::Vec3;

use orewyn::chunks::mobs::{MobBatch, MobSense};

use super::body::distance_sq;
use crate::kinds::Kind;

/// How far the block that a batch has a player in can be from where they were at a hit.
const MOVED: f64 = 3.0;

/// Whom an owner is at odds with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Foe {
    /// The mob of this ID.
    Mob(u128),
    /// The player who stood here.
    Player(Vec3),
}

/// A player hit something, or was hit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clash {
    /// Where that player stood.
    pub owner: Vec3,
    /// Whom their pets go for.
    pub foe: Foe,
}

/// The player of `batch` who stands nearest to `at`.
fn player_at(batch: &MobBatch, at: Vec3) -> Option<(u128, Vec3)> {
    let near = batch
        .players
        .iter()
        .filter(|p| distance_sq(p.feet, at) <= MOVED * MOVED);
    near.min_by(|a, b| distance_sq(a.feet, at).total_cmp(&distance_sq(b.feet, at)))
        .map(|p| (p.id, p.feet))
}

fn fights(mob: &MobSense) -> bool {
    matches!(Kind::of(&mob.kind), Some(Kind::Walks(a)) if a.fights.is_some())
}

/// Tells the pets of each player of `clashes` who their foe is, as if the foe had hit them,
/// unless something hits them now. A sitting one stays, and none goes for a pet of its owner.
pub fn take_sides(batch: &mut MobBatch, clashes: &[Clash]) {
    let mut sides: Vec<(Vec3, u128)> = Vec::new();
    for clash in clashes {
        let Some((_, owner)) = player_at(batch, clash.owner) else {
            continue;
        };
        let foe = match clash.foe {
            Foe::Mob(id) => Some(id),
            Foe::Player(at) => player_at(batch, at).map(|(id, _)| id),
        };
        let own = |id| {
            let pet = |m: &MobSense| m.id == id && m.owner == Some(owner);
            batch.mobs.iter().any(pet)
        };
        sides.extend(foe.filter(|&id| !own(id)).map(|id| (owner, id)));
    }
    for mob in &mut batch.mobs {
        let free = mob.hurt_by.is_none() && !mob.sitting && !mob.baby;
        if free && mob.owner.is_some() && fights(mob) {
            let side = sides.iter().rev().find(|(o, _)| mob.owner == Some(*o));
            mob.hurt_by = side.map(|&(_, foe)| foe);
        }
    }
}
