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
            self.0.push(Clash { owner, foe });
        }
    }

    pub(super) fn hit_a_mob(&mut self, ctx: &mut Ctx, hit: &EntityDamage) {
        if let Some(by) = hit.attacker {
            self.keep(ctx, by, Foe::Mob(hit.entity.uuid));
        }
    }

    /// A hit between players gives the pets of each a foe.
    pub(super) fn hit_a_player(&mut self, ctx: &mut Ctx, hit: &PlayerDamage) {
        let victim = hit.player;
        let Some(attacker) = hit.attacker.filter(|&a| a != victim) else {
            return;
        };
        for (owner, other) in [(attacker, victim), (victim, attacker)] {
            if let Some(at) = feet(ctx, other) {
                self.keep(ctx, owner, Foe::Player([at.x, at.y, at.z]));
            }
        }
    }

    /// The hits since the last call.
    pub(super) fn take(&mut self) -> Vec<Clash> {
        core::mem::take(&mut self.0)
    }
}
