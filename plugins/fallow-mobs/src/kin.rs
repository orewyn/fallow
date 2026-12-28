//! Whom the wild mobs shun and trust. A mind sees one mob only, and no sneaking, so this reads
//! the whole batch before the minds choose and their answers after.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use orewyn::chunks::mobs::{MobAnswer, MobBatch, MobSense};

use crate::kinds::Kind;

/// How far a wild mob notices a player who does not sneak.
const NOTICES: f64 = 16.0;
/// How far from its mother or father a newborn is.
const BY_PARENT: f64 = 4.0;
/// The most mobs, clicks and couples that are kept. The oldest goes first.
const MOST: usize = 1024;

fn distance_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum()
}

fn is_wild(mob: &MobSense) -> bool {
    matches!(Kind::of(&mob.kind), Some(Kind::Walks(a)) if a.wild.is_some())
}

/// Makes room for one more in `list`.
fn room<T>(list: &mut Vec<T>) {
    if list.len() >= MOST {
        list.remove(0);
    }
}

/// The babies of the couples that the minds made, as the batches first show them.
#[derive(Debug, Default)]
pub struct Births {
    /// The couples that had a baby that has not been seen yet.
    couples: Vec<(u128, u128)>,
    /// The babies that have been seen.
    young: BTreeSet<u128>,
}

impl Births {
    /// Notes the couples of `answers`, and returns each baby among `cares` of `batch` that
    /// is new beside one of them, with its parents.
    pub fn born(
        &mut self,
        batch: &MobBatch,
        answers: &[MobAnswer],
        cares: impl Fn(&MobSense) -> bool,
    ) -> Vec<(u128, [u128; 2])> {
        let mut born = Vec::new();
        for baby in batch.mobs.iter().filter(|m| m.baby && cares(m)) {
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
            let at = self
                .couples
                .iter()
                .position(|&(a, b)| beside(a) || beside(b));
            if let Some(at) = at {
                let (a, b) = self.couples.remove(at);
                born.push((baby.id, [a, b]));
            }
        }
        for answer in answers {
            let Some(mate) = answer.action.mate else {
                continue;
            };
            let parent = batch.mobs.iter().find(|m| m.number == answer.number);
            let Some(parent) = parent.filter(|m| cares(m)) else {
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

/// What the wild mobs remember of players: who they trust, which a baby has from whoever fed
/// its parents.
///
/// `ponytail:` whoever clicked a parent last counts as the one who fed it. Upgrade path: the
/// SDK tells who fed a mob.
#[derive(Debug, Default)]
pub struct Kin {
    /// The mobs that a player clicked, with that player.
    clicked: Vec<(u128, u128)>,
    births: Births,
    trusted: BTreeMap<u128, Vec<u128>>,
}

impl Kin {
    /// The player `player` clicked the mob `mob`.
    pub fn clicked(&mut self, mob: u128, player: u128) {
        self.clicked.retain(|&(known, _)| known != mob);
        room(&mut self.clicked);
        self.clicked.push((mob, player));
    }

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

    /// Has each wild mob of `batch` run from the nearest player near it that it does not
    /// trust and that is not one of `quiet`, who sneak.
    pub fn alarm(&self, batch: &mut MobBatch, quiet: &[u128]) {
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

    /// Gives each wild baby of `batch` that is new beside a couple of `answers` the trust
    /// in whoever fed its parents. Returns those babies, each with whom it trusts now.
    pub fn born(&mut self, batch: &MobBatch, answers: &[MobAnswer]) -> Vec<(u128, Vec<u128>)> {
        let mut born = Vec::new();
        for (baby, [a, b]) in self.births.born(batch, answers, is_wild) {
            let fed = |mob| self.clicked.iter().find(|c| c.0 == mob).map(|c| c.1);
            let mut players: Vec<u128> = [a, b].into_iter().filter_map(fed).collect();
            players.dedup();
            if !players.is_empty() {
                self.trust(baby, players.clone());
                born.push((baby, players));
            }
        }
        born
    }
}

#[cfg(test)]
mod tests;
