//! Going for a player on sight, as vanilla does. orewyn picks no target for the mobs of a
//! plugin, so the mind looks for one: the nearest player that it sees within its range, or who
//! hit it. It forgets one that it has not seen for 3 seconds.
//!
//! `ponytail:` players only. A zombie goes for no villager, golem or turtle. Upgrade path:
//! the mobs of `near` as targets (fallow#243).

use alloc::vec::Vec;

use orewyn::chunks::mobs::{MobPlayer, MobSenses, MobTarget, MobWorld};
use orewyn::mobs::block_of;

use super::body::distance_sq;
use super::grudge::may_go_for;

/// The ticks between two looks around.
const EVERY: u32 = 10;
/// How long it goes on for a target that it no longer sees.
const MEMORY: u32 = 60;
/// The blocks between two checks of a line of sight.
const STEP: f64 = 0.25;

/// Whom one mob goes for.
#[derive(Debug)]
pub(super) struct Hunt {
    range: f64,
    /// The player and the ticks left.
    at: Option<(u128, u32)>,
    /// Who had hit it in the last tick.
    hit_by: Option<u128>,
    /// It was hurt a moment before the last tick.
    hurt: bool,
    /// Spreads the looks of the mobs over the ticks.
    age: u32,
}

/// Whether no solid block is between `from` and `to`.
///
/// `ponytail:` a block is solid as a whole, so it sees past no slab or fence. Upgrade path:
/// a ray over the shapes, when `MobWorld` gives one.
pub(super) fn sees(world: &dyn MobWorld, from: [f64; 3], to: [f64; 3]) -> bool {
    let long = libm::sqrt(distance_sq(from, to));
    let mut walked = STEP;
    while walked < long {
        let part = walked / long;
        let at = [0, 1, 2].map(|i| from[i] + (to[i] - from[i]) * part);
        if world.solid(block_of(at)) {
            return false;
        }
        walked += STEP;
    }
    true
}

impl Hunt {
    pub(super) fn new(range: f64, seed: u64) -> Self {
        Self {
            range,
            at: None,
            hit_by: None,
            hurt: false,
            age: u32::try_from(seed % u64::from(EVERY)).unwrap_or(0),
        }
    }

    /// One tick: whom the mob goes for from now on.
    pub(super) fn tick(&mut self, senses: &MobSenses<'_>, world: &dyn MobWorld) -> MobTarget {
        self.age = self.age.wrapping_add(1);
        let new = senses.hurt_by != self.hit_by || (senses.hurt && !self.hurt);
        (self.hit_by, self.hurt) = (senses.hurt_by, senses.hurt);
        if let Some(by) = senses.hurt_by.filter(|&by| new && may_go_for(senses, by)) {
            self.at = Some((by, MEMORY));
        }
        self.at = self.at.and_then(|(id, left)| {
            let player = senses.players.iter().find(|p| p.id == id)?;
            let seen = senses.sees_target && senses.target == Some(player.feet);
            let left = if seen { MEMORY } else { left.checked_sub(1)? };
            may_go_for(senses, id).then_some((id, left))
        });
        if self.at.is_none() && self.age.is_multiple_of(EVERY) {
            self.at = self.look(senses, world).map(|id| (id, MEMORY));
        }
        match self.at {
            Some((id, _)) => MobTarget::Entity(id),
            // A mind that started again leaves whom the one before it chose.
            None if senses.target.is_some() => MobTarget::Nobody,
            None => MobTarget::Keep,
        }
    }

    /// The nearest player within range that it sees.
    fn look(&self, senses: &MobSenses<'_>, world: &dyn MobWorld) -> Option<u128> {
        let [x, y, z] = senses.feet;
        let eyes = [x, y + f64::from(senses.size[2]), z];
        let far = |p: &MobPlayer| distance_sq(senses.feet, p.feet);
        let mut near: Vec<&MobPlayer> = senses
            .players
            .iter()
            .filter(|p| far(p) <= self.range * self.range && may_go_for(senses, p.id))
            .collect();
        near.sort_by(|a, b| far(a).total_cmp(&far(b)));
        let seen = |p: &&MobPlayer| sees(world, eyes, [p.feet[0], p.eye_y, p.feet[2]]);
        near.into_iter().find(seen).map(|p| p.id)
    }
}
