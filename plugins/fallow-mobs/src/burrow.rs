//! What the minds of mobs cannot do by themselves, for the types that dig and that lay an egg
//! in place of a baby: a mind sees no block but its ground, and drops no item.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use orewyn::chunks::{BlockPos, Vec3};

use orewyn::chunks::mobs::{MobAnswer, MobBatch, MobForage, MobSense, MobSurroundings};
use orewyn::chunks::ticks::TickRandom;

use crate::behaviour::Animal;
use crate::kinds::Kind;

/// The ticks between the looks of one mob, the places of one look and how far they are.
const EVERY: u64 = 20;
const PLACES: usize = 10;
const SIDE: i32 = 10;
const HEIGHT: i32 = 3;
/// The ticks before a parent gives another egg.
const REST: u64 = 6_000;

fn animal(mob: &MobSense) -> Option<Animal> {
    let Some(Kind::Walks(animal)) = Kind::of(&mob.kind) else {
        return None;
    };
    (!mob.baby).then_some(animal)
}

/// Tells the mobs of `batch` that dig of a place to dig at, now and then. `diggable` answers
/// the first of some blocks that a mob can dig in, and `calls` counts the batches.
pub fn scent(
    batch: &mut MobBatch,
    calls: u64,
    mut diggable: impl FnMut(&[BlockPos]) -> Option<BlockPos>,
) {
    for mob in &mut batch.mobs {
        let looks = (calls + mob.number).is_multiple_of(EVERY);
        if !looks || !animal(mob).is_some_and(|a| a.digs) {
            continue;
        }
        let mut random = TickRandom::new(&[mob.seed, calls]);
        let BlockPos { x, y, z } = orewyn::mobs::block_of(mob.feet);
        let places: Vec<BlockPos> = (0..PLACES)
            .map(|_| {
                let mut near = |r: i32| random.next_between(-r, r);
                BlockPos::new(x + near(SIDE), y - 1 + near(HEIGHT), z + near(SIDE))
            })
            .collect();
        mob.forage = Some(MobForage {
            found: Some(MobSurroundings {
                flower: diggable(&places),
                hive: None,
            }),
            ..MobForage::default()
        });
    }
}

/// An egg that drops where a parent stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Egg {
    /// The feet of the parent.
    pub at: Vec3,
    /// The item, as `namespace:name`.
    pub item: &'static str,
}

/// The parents that laid an egg a short while ago.
///
/// `ponytail:` in memory, the parents stay in love and no statistic counts. Upgrade path: a
/// breeding rule that drops an item ([orewyn#2597](https://github.com/orewyn/orewyn/issues/2597)).
#[derive(Debug, Default)]
pub struct Eggs {
    /// The call until which each parent gives no other egg, by its ID.
    resting: BTreeMap<u128, u64>,
}

impl Eggs {
    /// Takes the babies out of `answers` whose parents give an egg instead, and answers the
    /// eggs that drop now. `calls` counts the batches.
    pub fn take(&mut self, batch: &MobBatch, answers: &mut [MobAnswer], calls: u64) -> Vec<Egg> {
        self.resting.retain(|_, until| *until > calls);
        let mut eggs = Vec::new();
        for answer in answers {
            let parent = batch.mobs.iter().find(|m| m.number == answer.number);
            let laid = parent.and_then(|m| Some((m, animal(m)?.egg?)));
            let Some(((mob, item), mate)) = laid.zip(answer.action.mate) else {
                continue;
            };
            answer.action.mate = None;
            if [mob.id, mate]
                .iter()
                .all(|id| !self.resting.contains_key(id))
            {
                self.resting
                    .extend([mob.id, mate].map(|id| (id, calls + REST)));
                eggs.push(Egg { at: mob.feet, item });
            }
        }
        eggs
    }
}

#[cfg(test)]
mod tests;
