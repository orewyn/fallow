//! What the axolotls of a plugin need beyond their minds: they dry out, play dead when they are
//! hurt, and help a player who kills what they fought.

use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;
use orewyn::chunks::Vec3;

use orewyn::chunks::mobs::{MobAnswer, MobBatch, MobTarget};
use orewyn::chunks::ticks::TickRandom;

use crate::behaviour::Notes;

/// The ticks out of water after which it is hurt, and between two hurts then.
const AIR: u32 = 6_000;
const PAST: u32 = 20;
/// The damage of drying out.
pub const DRY_DAMAGE: f32 = 2.0;
/// The ticks for which it plays dead, and what regeneration heals in them.
pub const PLAYS_DEAD: u32 = 200;
const HEALED: f32 = 4.0;
/// The most axolotls that are kept count of. The oldest go first.
const MOST: usize = 4_096;

/// What is kept of one axolotl.
#[derive(Debug)]
struct One {
    notes: Arc<Notes>,
    uuid: u128,
    at: Vec3,
    /// The ticks out of water.
    dry: u32,
    /// The health that it has lost, as far as this knows.
    lost: f32,
    /// Whom it last went for.
    fought: Option<u128>,
}

/// The axolotls whose minds a plugin runs.
///
/// `ponytail:` rain does not wet them, and what is kept is lost on a reload, as is the count of
/// lost health after a restart. Upgrade paths: the weather as a sense, and the health of a mob.
#[derive(Debug, Default)]
pub struct Axolotls {
    all: BTreeMap<u64, One>,
    calls: u64,
}

/// Counts a tick out of water. Returns whether it is hurt for it now.
const fn dries(dry: &mut u32, wet: bool) -> bool {
    if wet {
        *dry = 0;
        return false;
    }
    *dry += 1;
    if *dry < AIR + PAST {
        return false;
    }
    *dry = AIR;
    true
}

impl Axolotls {
    /// Keeps the notes of the mind that was made with `seed`.
    pub fn watch(&mut self, seed: u64, notes: Arc<Notes>) {
        if self.all.len() >= MOST {
            self.all.pop_first();
        }
        let one = One {
            notes,
            uuid: 0,
            at: [0.0; 3].into(),
            dry: 0,
            lost: 0.0,
            fought: None,
        };
        self.all.insert(seed, one);
    }

    /// Takes a tick of the mobs and their `answers`. Returns the axolotls that dry out now.
    pub fn tick(&mut self, batch: &MobBatch, answers: &[MobAnswer]) -> Vec<u128> {
        let mut hurt = Vec::new();
        for mob in &batch.mobs {
            let Some(one) = self.all.get_mut(&mob.seed) else {
                continue;
            };
            (one.uuid, one.at) = (mob.id, mob.feet);
            let answer = answers.iter().find(|a| a.number == mob.number);
            if let Some(MobTarget::Entity(prey)) = answer.map(|a| a.action.target) {
                one.fought = Some(prey);
            }
            if dries(&mut one.dry, one.notes.wet()) {
                hurt.push(mob.id);
            }
        }
        hurt
    }

    /// An axolotl `uuid` in water is hurt by someone. Returns whether it plays dead now.
    pub fn hurt(&mut self, uuid: u128, damage: f32, health: f32) -> bool {
        self.calls = self.calls.wrapping_add(1);
        let Some(one) = self.all.values_mut().find(|one| one.uuid == uuid) else {
            return false;
        };
        let left = health - one.lost;
        one.lost += damage;
        if damage >= left || !one.notes.wet() || one.notes.playing_dead() {
            return false;
        }
        #[allow(
            clippy::cast_possible_truncation,
            reason = "the two halves of a UUID seed the draw"
        )]
        let mut random = TickRandom::new(&[uuid as u64, self.calls]);
        #[allow(clippy::cast_precision_loss, reason = "0 to 2")]
        let low = (random.next_below(3) as f32) < damage || left < health / 2.0;
        if random.next_below(3) != 0 || !low {
            return false;
        }
        one.notes.play_dead(PLAYS_DEAD);
        one.lost = (one.lost - HEALED).max(0.0);
        true
    }

    /// Where the axolotls are that fought `prey`. Forgets an axolotl that is `prey` itself.
    pub fn fought(&mut self, prey: u128) -> Vec<Vec3> {
        self.all.retain(|_, one| one.uuid != prey);
        let fought = self.all.values_mut().filter(|one| one.fought == Some(prey));
        fought
            .map(|one| {
                one.fought = None;
                one.at
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_hurt_after_five_minutes_out_of_water_and_every_second_then() {
        let mut dry = 0;
        let hurt: Vec<u32> = (1..=6_060).filter(|_| dries(&mut dry, false)).collect();
        assert_eq!(hurt, [6_020, 6_040, 6_060]);
        assert!(!dries(&mut dry, true));
        assert_eq!(dry, 0);
    }
}
