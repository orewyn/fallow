//! Schools of fish, as in vanilla 26.4.1: a fish with no school now and then gathers the fish
//! near it behind a leader, and they follow while the leader is within 11 blocks. A mind sees
//! no schools, so this reads the whole batch.

use super::body::within_box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use orewyn::chunks::Vec3;

use orewyn::chunks::mobs::{MobBatch, MobPeer, MobSense};
use orewyn::chunks::ticks::TickRandom;
use orewyn::mobs::goals::{Flag, Flags, Goal};

use super::body::distance_sq;
use super::{Body, Wanted};
use crate::kinds::Kind;

/// The ticks between two looks for a school, and by how many more.
const LOOK: u32 = 200;
const LOOK_MORE: u32 = 20;
/// The blocks to each side and up and down within which it finds one.
const FINDS: f64 = 8.0;
/// The square of how far behind it still follows.
const KEEPS: f64 = 121.0;
/// The ticks between two ways to the leader.
const REPATH: u32 = 10;
/// A fish that no batch held for this many calls is forgotten.
const FORGOTTEN: u64 = 1_200;

#[derive(Debug, Default)]
struct Fish {
    leader: Option<u128>,
    wait: u32,
    seen: u64,
}

/// The schools of the fish of every world.
///
/// Pass each batch through [`lead`](Self::lead) before the minds choose.
#[derive(Debug, Default)]
pub struct Schools {
    fish: BTreeMap<u128, Fish>,
    calls: u64,
}

impl Schools {
    /// Gathers and keeps the schools of the batch, and puts the feet of the leader of each
    /// follower where a tamed mob has those of its owner: no fish has one.
    pub fn lead(&mut self, batch: &mut MobBatch) {
        self.calls += 1;
        for i in 0..batch.mobs.len() {
            let Some(mob) = batch.mobs.get(i) else {
                continue;
            };
            let Some(Kind::Fish { school }) = Kind::of(&mob.kind) else {
                continue;
            };
            let feet = self.follow(batch, mob, school);
            if let Some(mob) = batch.mobs.get_mut(i) {
                mob.owner = feet;
            }
        }
        let now = self.calls;
        if now.is_multiple_of(FORGOTTEN) {
            self.fish.retain(|_, fish| now - fish.seen < FORGOTTEN);
        }
    }

    /// The feet of the leader that `mob` follows now.
    fn follow(&mut self, batch: &MobBatch, mob: &MobSense, school: usize) -> Option<Vec3> {
        let peers = batch.senses(mob).peers;
        let wait = LOOK + TickRandom::new(&[mob.seed, self.calls]).next_below(LOOK_MORE);
        let size = self.size(peers, mob.id);
        let fish = self.fish.entry(mob.id).or_insert_with(|| Fish {
            wait,
            ..Fish::default()
        });
        fish.seen = self.calls;
        if let Some(leader) = fish.leader {
            let found = peers.iter().find(|p| p.id == leader);
            let kept = found.filter(|p| distance_sq(mob.feet, p.feet) <= KEEPS);
            fish.leader = kept.map(|p| p.id);
            return kept.map(|p| p.feet);
        }
        if size > 1 {
            return None;
        }
        fish.wait = fish.wait.saturating_sub(1);
        if fish.wait == 0 {
            fish.wait = wait;
            self.gather(peers, mob, school);
        }
        None
    }

    /// How many fish the school of the leader `id` holds, itself among them.
    fn size(&self, peers: &[MobPeer], id: u128) -> usize {
        let follows = |p: &&MobPeer| self.leader(p.id) == Some(id);
        1 + peers.iter().filter(follows).count()
    }

    fn leader(&self, id: u128) -> Option<u128> {
        self.fish.get(&id).and_then(|f| f.leader)
    }

    /// Puts the fish near `mob` that follow none behind a school with room, or else behind one
    /// of them.
    fn gather(&mut self, peers: &[MobPeer], mob: &MobSense, school: usize) {
        let near: Vec<u128> = peers
            .iter()
            .filter(|p| within_box(p.feet - mob.feet, FINDS, FINDS))
            .map(|p| p.id)
            .collect();
        let open = |id: &u128| {
            let size = self.size(peers, *id);
            size > 1 && size < school
        };
        let lone = |id: &u128| self.leader(*id).is_none() && self.size(peers, *id) == 1;
        let leader = near.iter().copied().find(open);
        let leader = leader.or_else(|| near.iter().copied().find(lone));
        let leader = leader.unwrap_or(mob.id);
        let room = school.saturating_sub(self.size(peers, leader));
        let joins: Vec<u128> = near
            .into_iter()
            .filter(|id| *id != leader && lone(id))
            .take(room)
            .collect();
        for id in joins {
            let fish = self.fish.entry(id).or_default();
            (fish.leader, fish.seen) = (Some(leader), self.calls);
        }
    }
}

/// Swims to the leader of its school, whose feet are where the body has those of an owner.
#[derive(Default)]
pub(super) struct Follow {
    wait: u32,
}

impl Goal<Body> for Follow {
    fn flags(&self) -> Flags {
        Flags::of(&[Flag::Move])
    }

    fn can_use(&mut self, body: &mut Body) -> bool {
        body.owner.is_some()
    }

    fn start(&mut self, _: &mut Body) {
        self.wait = 0;
    }

    fn every_tick(&self) -> bool {
        true
    }

    fn tick(&mut self, body: &mut Body) {
        self.wait = self.wait.saturating_sub(1);
        if let Some(leader) = body.owner.filter(|_| self.wait == 0) {
            self.wait = REPATH;
            body.wanted = Some(Wanted::Follow(leader, 1.0));
            body.walking = true;
        }
    }

    fn stop(&mut self, body: &mut Body) {
        body.wanted = Some(Wanted::Stay);
    }
}
