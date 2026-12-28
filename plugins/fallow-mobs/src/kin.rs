//! Whom the wild mobs shun and trust. A mind sees one mob only, and no sneaking, so this reads
//! the whole batch before the minds choose and their answers after.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use orewyn::chunks::mobs::{MobAnswer, MobBatch, MobPlayer, MobSense};

use crate::behaviour::distance_sq;
use crate::kinds::Kind;

/// How far a wild mob notices a player who does not sneak.
const NOTICES: f64 = 16.0;
/// How near a player who fed a mob stands.
const FEEDS: f64 = 6.0;
/// How far from its mother or father a newborn is.
const BY_PARENT: f64 = 4.0;
/// The most mobs, feedings and couples that are kept. The oldest goes first.
const MOST: usize = 1024;

fn is_wild(mob: &MobSense) -> bool {
    matches!(Kind::of(&mob.kind), Some(Kind::Walks(a)) if a.wild.is_some())
}

/// Makes room for one more in `list`.
fn room<T>(list: &mut Vec<T>) {
    if list.len() >= MOST {
        list.remove(0);
    }
}

/// What the wild mobs remember of players: who they trust, which a baby has from whoever fed
/// its parents.
///
/// `ponytail:` the nearest player with food in hand, or else the nearest, counts as the one
/// who fed a mob that falls in love. Upgrade path: the SDK tells who fed a mob.
#[derive(Debug, Default)]
pub struct Kin {
    /// The mobs that a player fed, with that player.
    fed: Vec<(u128, u128)>,
    /// The mobs that were in love in the last batch that had them.
    loving: BTreeSet<u128>,
    /// The couples that had a baby that has not been seen yet.
    couples: Vec<(u128, u128)>,
    /// The babies that have been seen.
    young: BTreeSet<u128>,
    trusted: BTreeMap<u128, Vec<u128>>,
}

impl Kin {
    /// The mob `mob` trusts `players`, as its saved data says.
    pub fn trust(&mut self, mob: u128, players: Vec<u128>) {
        if !players.is_empty() && (self.trusted.len() < MOST || self.trusted.contains_key(&mob)) {
            self.trusted.insert(mob, players);
        }
    }

    fn trusts(&self, mob: u128, player: u128) -> bool {
        self.trusted
            .get(&mob)
            .is_some_and(|all| all.contains(&player))
    }

    /// Notes who fed each wild mob of `batch` that has just fallen in love.
    fn courting(&mut self, batch: &MobBatch) {
        for mob in batch.mobs.iter().filter(|m| is_wild(m)) {
            if !mob.in_love {
                self.loving.remove(&mob.id);
                continue;
            }
            if self.loving.len() >= MOST {
                self.loving.pop_first();
            }
            if !self.loving.insert(mob.id) {
                continue;
            }
            let near = batch
                .players
                .iter()
                .filter(|p| distance_sq(mob.feet, p.feet) <= FEEDS * FEEDS);
            let far = |p: &MobPlayer| (p.held[0].is_none(), distance_sq(mob.feet, p.feet));
            let feeder = near.min_by(|a, b| {
                let ((empty_a, a), (empty_b, b)) = (far(a), far(b));
                empty_a.cmp(&empty_b).then(a.total_cmp(&b))
            });
            if let Some(player) = feeder {
                self.fed.retain(|&(known, _)| known != mob.id);
                room(&mut self.fed);
                self.fed.push((mob.id, player.id));
            }
        }
    }

    /// Has each wild mob of `batch` run from the nearest player near it that it does not
    /// trust and that is not one of `quiet`, who sneak.
    pub fn alarm(&mut self, batch: &mut MobBatch, quiet: &[u128]) {
        self.courting(batch);
        for mob in batch.mobs.iter_mut().filter(|m| is_wild(m)) {
            let feet = mob.feet;
            let loud = batch.players.iter().filter(|p| {
                !p.harmless
                    && !quiet.contains(&p.id)
                    && !self.trusts(mob.id, p.id)
                    && distance_sq(feet, p.feet) <= NOTICES * NOTICES
            });
            let nearest =
                loud.min_by(|a, b| distance_sq(feet, a.feet).total_cmp(&distance_sq(feet, b.feet)));
            mob.threat = nearest.map(|p| p.feet).or(mob.threat);
        }
    }

    /// Notes the couples of `answers`, and gives each wild baby of `batch` that is new beside
    /// one of them the trust in whoever fed its parents. Returns those babies, each with whom
    /// it trusts now.
    pub fn born(&mut self, batch: &MobBatch, answers: &[MobAnswer]) -> Vec<(u128, Vec<u128>)> {
        let mut born = Vec::new();
        for baby in batch.mobs.iter().filter(|m| m.baby && is_wild(m)) {
            if self.young.len() >= MOST {
                self.young.pop_first();
            }
            if !self.young.insert(baby.id) {
                continue;
            }
            let beside = |id: u128| {
                let found = batch.mobs.iter().find(|m| m.id == id);
                found.is_some_and(|m| distance_sq(m.feet, baby.feet) <= BY_PARENT * BY_PARENT)
            };
            let Some(at) = self
                .couples
                .iter()
                .position(|&(a, b)| beside(a) || beside(b))
            else {
                continue;
            };
            let (a, b) = self.couples.remove(at);
            let fed = |mob| self.fed.iter().find(|c| c.0 == mob).map(|c| c.1);
            let mut players: Vec<u128> = [a, b].into_iter().filter_map(fed).collect();
            players.dedup();
            if !players.is_empty() {
                self.trust(baby.id, players.clone());
                born.push((baby.id, players));
            }
        }
        for answer in answers {
            let Some(mate) = answer.action.mate else {
                continue;
            };
            let parent = batch.mobs.iter().find(|m| m.number == answer.number);
            let Some(parent) = parent.filter(|m| is_wild(m)) else {
                continue;
            };
            let same = |&(a, b): &(u128, u128)| a == parent.id || b == parent.id;
            if !self.couples.iter().any(same) {
                room(&mut self.couples);
                self.couples.push((parent.id, mate));
            }
        }
        born
    }
}

#[cfg(test)]
mod tests;
