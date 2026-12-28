//! The anger of one that fights back, as vanilla does: whoever hurts it is its target for 20 to
//! 39 seconds. orewyn picks no target for the mobs of a plugin, so the mind keeps the anger.
//!
//! `ponytail:` it keeps no anger over a restart or a reload of the plugin. Upgrade path: a
//! component on the entity.

use orewyn::chunks::mobs::{MobNear, MobPlayer, MobSenses, MobTarget};
use orewyn::chunks::ticks::TickRandom;

/// The shortest and the longest anger, in ticks: 20 and 39 seconds.
const LASTS: [i32; 2] = [400, 780];

/// The types that no mob goes for in anger: they would blow up beside it, or fly.
const SPARED: [&str; 2] = ["creeper", "ghast"];

/// Whether a mob with these senses may go for `id`: a player that can be hurt and is not its
/// owner, or a mob near it that is not of [`SPARED`].
pub(super) fn may_go_for(senses: &MobSenses<'_>, id: u128) -> bool {
    let player = |p: &MobPlayer| p.id == id && !p.harmless && senses.owner != Some(p.feet);
    let mob = |m: &MobNear| m.id == id && !SPARED.contains(&m.kind.as_str());
    senses.players.iter().any(player) || senses.near.iter().any(mob)
}

/// Whom one mob is angry at, and for how long.
#[derive(Debug, Default)]
pub(super) struct Grudge {
    /// Whom, and the ticks left.
    at: Option<(u128, u32)>,
    /// Who had hit it in the last tick.
    hit_by: Option<u128>,
    /// It was hurt a moment before the last tick.
    hurt: bool,
}

impl Grudge {
    /// One tick: a new hit starts the anger again.
    pub(super) fn tick(&mut self, senses: &MobSenses<'_>, random: &mut TickRandom) -> MobTarget {
        let new = senses.hurt_by != self.hit_by || (senses.hurt && !self.hurt);
        (self.hit_by, self.hurt) = (senses.hurt_by, senses.hurt);
        if let Some(by) = senses.hurt_by.filter(|&by| new && may_go_for(senses, by)) {
            let [least, most] = LASTS;
            self.at = Some((by, random.next_between(least, most).unsigned_abs()));
        }
        self.at = self
            .at
            .filter(|&(at, left)| left > 0 && may_go_for(senses, at))
            .map(|(at, left)| (at, left - 1));
        match self.at {
            Some((at, _)) => MobTarget::Entity(at),
            // A mind that started again leaves whom the one before it chose.
            None if senses.target.is_some() => MobTarget::Nobody,
            None => MobTarget::Keep,
        }
    }
}
