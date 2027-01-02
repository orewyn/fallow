//! The homes and the eggs of the mobs that nest. Their minds walk and dig: this says where to,
//! and who of two that breed carries the egg.
//!
//! `ponytail:` a loaded mob only: one that unloads keeps its home and its egg in its saved
//! data, and is asked again. Upgrade path: none needed.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use orewyn::chunks::{BlockPos, Vec3};

use orewyn::chunks::mobs::{MobAnswer, MobBatch, MobForage, MobHive, MobSense, MobSurroundings};
use orewyn::chunks::ticks::TickRandom;

use crate::kinds::Kind;

/// The ticks between the looks of one mob, the places of one look and how far they are.
const EVERY: u64 = 20;
const PLACES: usize = 20;
const SIDE: i32 = 4;
const HEIGHT: i32 = 1;
/// How near its home one digs, as vanilla's turtle does, and how near it walks while it has
/// found no sand.
const NEAR: f64 = 9.0;
const AT: f64 = 2.0;
/// The most eggs of one nest.
const EGGS: u32 = 4;
/// The most mobs that are kept. The first goes first.
const MOST: usize = 4_096;

/// What is kept of one mob.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Nest {
    /// Where it goes back to.
    pub home: Option<BlockPos>,
    /// It carries an egg.
    pub egg: bool,
    /// The sand block that it digs on.
    spot: Option<BlockPos>,
}

/// The eggs that one lays now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clutch {
    /// The mob that lays.
    pub mob: u128,
    /// The block that the eggs go into.
    pub at: BlockPos,
    /// How many eggs, from 1 to 4.
    pub eggs: u32,
}

/// The mobs that nest.
#[derive(Debug, Default)]
pub struct Nests {
    all: BTreeMap<u128, Nest>,
}

fn nests(mob: &MobSense) -> bool {
    matches!(Kind::of(&mob.kind), Some(Kind::Amphibious(kind)) if kind.nests)
}

/// Whether `home` is more than `blocks` from `feet`.
fn far(feet: Vec3, home: BlockPos, blocks: f64) -> bool {
    let off = feet - crate::behaviour::block_centre(home);
    off.x * off.x + off.y * off.y + off.z * off.z > blocks * blocks
}

/// The blocks under some places near `mob`, the one that it stands on first.
fn places(mob: &MobSense, calls: u64) -> Vec<BlockPos> {
    let mut random = TickRandom::new(&[mob.seed, calls]);
    let BlockPos { x, y, z } = orewyn::mobs::block_of(mob.feet);
    let mut places = Vec::from([BlockPos::new(x, y - 1, z)]);
    places.extend((0..PLACES).map(|_| {
        let mut near = |r: i32| random.next_between(-r, r);
        BlockPos::new(x + near(SIDE), y - 1 + near(HEIGHT), z + near(SIDE))
    }));
    places
}

impl Nests {
    /// The mobs of `batch` that nest and of which nothing is known yet. Until
    /// [`learn`](Self::learn) they have no home and carry no egg.
    pub fn unknown(&mut self, batch: &MobBatch) -> Vec<(u128, BlockPos)> {
        let mut new = Vec::new();
        for mob in batch.mobs.iter().filter(|mob| nests(mob)) {
            if !self.all.contains_key(&mob.id) {
                if self.all.len() >= MOST {
                    self.all.pop_first();
                }
                self.all.insert(mob.id, Nest::default());
                new.push((mob.id, orewyn::mobs::block_of(mob.feet)));
            }
        }
        new
    }

    /// What the saved data of `mob` says.
    pub fn learn(&mut self, mob: u128, home: BlockPos, egg: bool) {
        if let Some(nest) = self.all.get_mut(&mob) {
            (nest.home, nest.egg) = (Some(home), egg);
        }
    }

    /// Tells the minds of the mobs of `batch` that carry an egg where to go: home, and there
    /// to a block of sand, which `sand` picks. `calls` counts the batches.
    pub fn before(
        &mut self,
        batch: &mut MobBatch,
        calls: u64,
        mut sand: impl FnMut(&[BlockPos]) -> Option<BlockPos>,
    ) {
        for mob in batch.mobs.iter_mut().filter(|mob| nests(mob)) {
            let Some(nest) = self.all.get_mut(&mob.id) else {
                continue;
            };
            let home = nest.home.filter(|_| nest.egg && !mob.baby);
            let near = home.filter(|&home| !far(mob.feet, home, NEAR));
            let looks = (calls + mob.number).is_multiple_of(EVERY);
            if looks {
                nest.spot = near.and_then(|_| nest.spot.or_else(|| sand(&places(mob, calls))));
            }
            // It walks home until it is near and sees sand to dig.
            let goes = home.filter(|&home| nest.spot.is_none() && far(mob.feet, home, AT));
            let found = looks.then(|| MobSurroundings {
                flower: nest.spot,
                hive: goes.map(|home| MobHive {
                    hive: home,
                    door: home,
                }),
            });
            mob.forage = Some(MobForage {
                nectar: home.is_some(),
                homeward: goes.is_some(),
                found,
            });
        }
    }

    /// Takes the breeding and the digging of `answers`: one of two that breed carries an egg,
    /// and one with an egg that has dug lays. Returns what is laid, and the mobs whose egg
    /// is new.
    pub fn after(
        &mut self,
        batch: &MobBatch,
        answers: &mut [MobAnswer],
        calls: u64,
    ) -> (Vec<Clutch>, Vec<u128>) {
        let (mut clutches, mut bred) = (Vec::new(), Vec::new());
        for answer in answers {
            let sensed = batch.mobs.iter().find(|m| m.number == answer.number);
            let Some(mob) = sensed.filter(|mob| nests(mob)) else {
                continue;
            };
            if let Some(mate) = answer.action.mate {
                let carries = |id| self.all.get(&id).is_some_and(|n| n.egg);
                if carries(mob.id) || carries(mate) {
                    answer.action.mate = None;
                } else if let Some(nest) = self.all.get_mut(&mob.id) {
                    nest.egg = true;
                    bred.push(mob.id);
                }
            }
            let nest = self.all.get(&mob.id).filter(|n| n.egg && !mob.baby);
            // A mob with an egg digs to lay it, and drops nothing.
            if let Some(nest) = nest.filter(|_| answer.action.lays) {
                answer.action.lays = false;
                let mut random = TickRandom::new(&[mob.seed, calls]);
                let eggs = 1 + random.next_below(EGGS);
                clutches.extend(nest.spot.map(|spot| Clutch {
                    mob: mob.id,
                    at: BlockPos {
                        y: spot.y + 1,
                        ..spot
                    },
                    eggs,
                }));
            }
        }
        (clutches, bred)
    }

    /// The eggs of `mob` are laid.
    pub fn laid(&mut self, mob: u128) {
        if let Some(nest) = self.all.get_mut(&mob) {
            (nest.egg, nest.spot) = (false, None);
        }
    }

    /// Looks for another block of sand for `mob`, whose last one took no eggs.
    pub fn missed(&mut self, mob: u128) {
        if let Some(nest) = self.all.get_mut(&mob) {
            nest.spot = None;
        }
    }
}
