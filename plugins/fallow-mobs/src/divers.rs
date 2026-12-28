//! What the divers of a plugin need beyond their minds: they dry out, the players who swim
//! with them get what they give, and one that was fed finds where to lead.

use alloc::collections::{BTreeMap, VecDeque};
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::mobs::MobBatch;

use crate::behaviour::DiverNotes;
use crate::dry::dries;

/// The ticks out of water after which it is hurt, and between two hurts then.
const AIR: u32 = 2_400;
const PAST: u32 = 10;
/// The damage of one hurt of drying out.
pub const DRY_DAMAGE: f32 = 1.0;
/// The structures that one that was fed leads to: vanilla's `dolphin_located`.
pub const TREASURE: [&str; 4] = [
    "minecraft:shipwreck",
    "minecraft:shipwreck_beached",
    "minecraft:ocean_ruin_cold",
    "minecraft:ocean_ruin_warm",
];
/// The most divers that are kept count of. The oldest go first.
const MOST: usize = 4_096;

#[derive(Debug)]
struct One<W> {
    notes: Arc<DiverNotes>,
    uuid: u128,
    at: [f64; 3],
    dry: u32,
    /// The world of the player who last used it.
    world: Option<W>,
}

/// A search for what one diver leads to.
#[derive(Debug)]
struct Hunt {
    seed: u64,
    from: [f64; 3],
    /// The searches that have no answer yet.
    open: Vec<u64>,
    best: Option<[i32; 2]>,
}

/// What the plugin does for the divers after a tick.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Due {
    /// Those that dry out now, by UUID.
    pub dry: Vec<u128>,
    /// The players who swim with one now, by UUID.
    pub graced: Vec<u128>,
}

/// The divers whose minds a plugin runs, in worlds that it knows by a `W`.
///
/// `ponytail:` what is kept is lost on a reload. Upgrade path: a component on the entity.
#[derive(Debug)]
pub struct Divers<W> {
    all: BTreeMap<u64, One<W>>,
    /// The divers that wait to search, as searches are few at a time.
    waiting: VecDeque<u64>,
    hunt: Option<Hunt>,
}

impl<W> Default for Divers<W> {
    fn default() -> Self {
        Self {
            all: BTreeMap::new(),
            waiting: VecDeque::new(),
            hunt: None,
        }
    }
}

fn far_sq(from: [f64; 3], [x, z]: [i32; 2]) -> f64 {
    let [dx, dz] = [f64::from(x) - from[0], f64::from(z) - from[2]];
    dx * dx + dz * dz
}

impl<W: Copy> Divers<W> {
    /// Keeps the notes of the mind that was made with `seed`.
    pub fn watch(&mut self, seed: u64, notes: Arc<DiverNotes>) {
        if self.all.len() >= MOST {
            self.all.pop_first();
        }
        let one = One {
            notes,
            uuid: 0,
            at: [0.0; 3],
            dry: 0,
            world: None,
        };
        self.all.insert(seed, one);
    }

    /// A player of `world` uses the diver `uuid`.
    pub fn used(&mut self, uuid: u128, world: W) {
        if let Some(one) = self.all.values_mut().find(|one| one.uuid == uuid) {
            one.world = Some(world);
        }
    }

    /// Takes a tick of the mobs, after their minds chose.
    pub fn tick(&mut self, batch: &MobBatch) -> Due {
        let mut due = Due::default();
        for mob in &batch.mobs {
            let Some(one) = self.all.get_mut(&mob.seed) else {
                continue;
            };
            (one.uuid, one.at) = (mob.id, mob.feet);
            if dries(&mut one.dry, one.notes.wet(), AIR, PAST) {
                due.dry.push(mob.id);
            }
            due.graced.extend(one.notes.take_companion());
            if one.notes.take_fed().is_some() && !self.waiting.contains(&mob.seed) {
                self.waiting.push_back(mob.seed);
            }
        }
        due
    }

    /// The world and the place to search from now, if a diver waits and no search is open.
    /// The searches for [`TREASURE`] are then told to [`searching`](Self::searching).
    pub fn next_search(&mut self) -> Option<(W, [f64; 3])> {
        if self.hunt.is_some() {
            return None;
        }
        while let Some(seed) = self.waiting.pop_front() {
            let Some(one) = self.all.get(&seed) else {
                continue;
            };
            let Some(world) = one.world else {
                continue;
            };
            self.hunt = Some(Hunt {
                seed,
                from: one.at,
                open: Vec::new(),
                best: None,
            });
            return Some((world, one.at));
        }
        None
    }

    /// The tickets of the searches that were opened. None ends the hunt.
    pub fn searching(&mut self, tickets: Vec<u64>) {
        match &mut self.hunt {
            Some(hunt) if !tickets.is_empty() => hunt.open = tickets,
            _ => self.hunt = None,
        }
    }

    /// The answer of a search: the column of what it found. After the last one, the diver
    /// leads to the nearest.
    pub fn found(&mut self, ticket: u64, at: Option<[i32; 2]>) {
        let Some(hunt) = &mut self.hunt else {
            return;
        };
        let Some(index) = hunt.open.iter().position(|&open| open == ticket) else {
            return;
        };
        hunt.open.swap_remove(index);
        let nearer = |&new: &[i32; 2]| {
            hunt.best
                .is_none_or(|old| far_sq(hunt.from, new) < far_sq(hunt.from, old))
        };
        if let Some(at) = at.filter(nearer) {
            hunt.best = Some(at);
        }
        if !hunt.open.is_empty() {
            return;
        }
        if let (Some(one), Some([x, z])) = (self.all.get(&hunt.seed), hunt.best) {
            one.notes.lead_to(x, z);
        }
        self.hunt = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_diver_that_was_fed_leads_to_the_nearest_find() {
        let mut divers = Divers::<()>::default();
        let notes = Arc::new(DiverNotes::default());
        divers.watch(7, Arc::clone(&notes));
        divers.used(0, ());
        divers.waiting.push_back(7);

        assert_eq!(divers.next_search(), Some(((), [0.0; 3])));
        divers.searching([1, 2, 3].into());
        assert_eq!(divers.next_search(), None);
        divers.found(2, Some([100, 0]));
        divers.found(1, Some([0, -40]));
        assert_eq!(notes.goal(), None);
        divers.found(3, None);
        assert_eq!(notes.goal(), Some([0, -40]));
    }
}
