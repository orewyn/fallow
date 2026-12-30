//! The hits of and on players, from which pets learn their owner's foes.

use fallow_mobs::{Clash, Foe};
use fallow_nearby::feet;
use orewyn::prelude::*;

/// The most hits that wait for a batch.
const MOST: usize = 64;

/// The hits since the last batch.
#[derive(Default)]
pub(crate) struct Sides(Vec<Clash>);

impl Sides {
    /// Keeps what `owner` is at odds with for the next batch.
    fn keep(&mut self, ctx: &mut Ctx, owner: PlayerHandle, foe: Foe) {
        if self.0.len() >= MOST {
            return;
        }
        if let Some(at) = feet(ctx, owner) {
            let owner = [at.x, at.y, at.z];
            self.0.push(Clash {
                owner: owner.into(),
                foe,
            });
        }
    }

    pub(super) fn hit_a_mob(&mut self, ctx: &mut Ctx, hit: &EntityDamage) {
        if let Some(by) = hit.attacker {
            self.keep(ctx, by, Foe::Mob(hit.entity.uuid.0));
        }
    }

    /// A swing of one player at another gives the pets of each a foe.
    ///
    /// `ponytail:` a melee swing only, so an arrow or a cancelled hit misleads them. To watch
    /// `player/damage` delays the death of a player until its killer is gone, and the message
    /// loses the name. Upgrade path: an Orewyn that keeps the name, then that event.
    pub(super) fn attacked(&mut self, ctx: &mut Ctx, swing: &PlayerAttack) {
        let attacker = swing.player;
        let HitTarget::Player(victim) = swing.target else {
            return;
        };
        for (owner, other) in [(attacker, victim), (victim, attacker)] {
            if let Some(at) = feet(ctx, other) {
                self.keep(ctx, owner, Foe::Player([at.x, at.y, at.z].into()));
            }
        }
    }

    /// The hits since the last call.
    pub(super) fn take(&mut self) -> Vec<Clash> {
        core::mem::take(&mut self.0)
    }
}
