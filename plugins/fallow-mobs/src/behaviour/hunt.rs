//! Going for a player on sight, as vanilla does. Orewyn picks no target for the mobs of a
//! plugin, so the mind looks for one: the nearest player that it sees within its range, or who
//! hit it. It forgets one that it has not seen for 3 seconds.
//!
//! `ponytail:` players only. A zombie goes for no villager, golem or turtle. Upgrade path:
//! the mobs of `near` as targets (Fallow#243).

use orewyn::chunks::Vec3;
use orewyn::chunks::mobs::{MobSenses, MobTarget};
use orewyn::chunks::ticks::TickRandom;

use super::body::distance_sq;
use super::grudge::may_go_for;
use super::light::lit;
use super::sight::{MEMORY, remembered, seen};

/// A hunter that the light calms gives up its target in one tick of this many.
const GIVES_UP: u32 = 100;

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
    /// One tick: whom the mob goes for from now on. A mob that the light calms, marked by
    /// [`mark_lit`](super::mark_lit), looks for nobody in it and lets go of its target now
    /// and then; who hits it is its target all the same.
    pub(super) fn tick(&mut self, senses: &MobSenses<'_>, random: &mut TickRandom) -> MobTarget {
        let new = senses.hurt_by != self.hit_by || (senses.hurt && !self.hurt);
        (self.hit_by, self.hurt) = (senses.hurt_by, senses.hurt);
        if let Some(by) = senses.hurt_by.filter(|&by| new && may_go_for(senses, by)) {
            self.at = Some((by, MEMORY));
        }
        self.at = self.at.and_then(|(id, left)| {
            let player = senses.players.iter().find(|p| p.id == id)?;
            let left = remembered(senses, player.feet, left)?;
            may_go_for(senses, id).then_some((id, left))
        });
        let calm = lit(senses);
        if calm && !new && self.at.is_some() && random.next_below(GIVES_UP) == 0 {
            self.at = None;
        } else if self.at.is_none() && !calm {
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
