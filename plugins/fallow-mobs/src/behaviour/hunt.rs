//! Going for a player on sight, as vanilla does. Orewyn picks no target for the mobs of a
//! plugin, so the mind looks for one: the nearest player that it sees within its range, or who
//! hit it. It forgets one that it has not seen for 3 seconds.
//!
//! `ponytail:` it looks for players only, and goes for a mob only when it is told that the mob
//! hit it. A zombie goes for no villager, golem or turtle. Upgrade path: the mobs of `near` as
//! targets on sight (Fallow#243).

use orewyn::chunks::Vec3;
use orewyn::chunks::mobs::{MobSenses, MobTarget};

use super::body::distance_sq;
use super::grudge::may_go_for;
use super::sight::{MEMORY, remembered, seen};

/// Whom one mob goes for.
#[derive(Debug, Default)]
pub(super) struct Hunt {
    /// The player and the ticks left.
    at: Option<(u128, u32)>,
    /// Who had hit it in the last tick.
    hit_by: Option<u128>,
    /// It was hurt a moment before the last tick.
    hurt: bool,
}

impl Hunt {
    /// One tick: whom the mob goes for from now on.
    pub(super) fn tick(&mut self, senses: &MobSenses<'_>) -> MobTarget {
        let new = senses.hurt_by != self.hit_by || (senses.hurt && !self.hurt);
        (self.hit_by, self.hurt) = (senses.hurt_by, senses.hurt);
        if let Some(by) = senses.hurt_by.filter(|&by| new && may_go_for(senses, by)) {
            self.at = Some((by, MEMORY));
        }
        self.at = self.at.and_then(|(id, left)| {
            let player = senses.players.iter().find(|p| p.id == id).map(|p| p.feet);
            let mob = || senses.near.iter().find(|m| m.id == id).map(|m| m.feet);
            let left = remembered(senses, player.or_else(mob)?, left)?;
            may_go_for(senses, id).then_some((id, left))
        });
        if self.at.is_none() {
            self.at = Self::look(senses).map(|id| (id, MEMORY));
        }
        match self.at {
            Some((id, _)) => MobTarget::Entity(id),
            // A mind that started again leaves whom the one before it chose.
            None if senses.target.is_some() => MobTarget::Nobody,
            None => MobTarget::Keep,
        }
    }

    /// The nearest player that it sees within its range.
    fn look(senses: &MobSenses<'_>) -> Option<u128> {
        let far = |at: Vec3| distance_sq(senses.feet, at);
        seen(senses, |kind| kind == "player")
            .filter(|p| may_go_for(senses, p.id))
            .min_by(|a, b| far(a.feet).total_cmp(&far(b.feet)))
            .map(|p| p.id)
    }
}
