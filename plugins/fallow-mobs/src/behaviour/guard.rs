//! What one that guards its young goes for without being hurt, as vanilla does: a player near it
//! and one of its babies, and the mobs that it hunts.
//! It goes for one that it sees, and forgets one that it has not seen for 3 seconds.

use orewyn::chunks::mobs::MobSenses;

use super::body::distance_sq;
use super::grudge::may_go_for;
use super::sight::{MEMORY, remembered, seen};

/// The blocks within which a player is too near a baby's guard.
pub(super) const PLAYER: f64 = 10.0;
/// The blocks to the sides, and up and down, within which a baby is guarded.
const BABY: [f64; 2] = [8.0, 4.0];
/// How far it runs after a player before it lets them go: its `follow_range`.
const KEEPS: f64 = 20.0;

/// What a mob that guards its young does.
#[derive(Debug, Clone, Copy)]
pub struct Guard {
    /// The types that it goes for by itself, without `minecraft:`.
    pub hunts: &'static [&'static str],
    /// Whether it stands on its hind legs before it bites, which only a polar bear shows.
    pub rears: bool,
}

/// Whom one mob went for of itself.
#[derive(Debug)]
pub(super) struct Watch {
    guard: Guard,
    /// The player or mob and the ticks left.
    at: Option<(u128, u32)>,
}

impl Watch {
    pub(super) const fn new(guard: Guard) -> Self {
        Self { guard, at: None }
    }

    pub(super) const fn rears(&self) -> bool {
        self.guard.rears
    }

    /// The player or mob that it goes for in this tick.
    pub(super) fn tick(&mut self, senses: &MobSenses<'_>) -> Option<u128> {
        let feet = senses.feet;
        let near = |at: [f64; 3], range: f64| distance_sq(feet, at) <= range * range;
        let player = |id: u128| senses.players.iter().find(|p| p.id == id);
        let kept = self.at.and_then(|(id, left)| {
            let at = match player(id) {
                Some(p) => (near(p.feet, KEEPS) && may_go_for(senses, id)).then_some(p.feet),
                None => senses.near.iter().find(|m| m.id == id).map(|m| m.feet),
            };
            Some((id, remembered(senses, at?, left)?))
        });
        let [side, height] = BABY;
        let guards = !senses.baby
            && senses.peers.iter().any(|p| {
                let far = |i: usize| (p.feet[i] - feet[i]).abs();
                p.baby && p.id != senses.id && far(0) <= side && far(1) <= height && far(2) <= side
            });
        let comes = || {
            seen(senses, |kind| kind == "player")
                .filter(|p| near(p.feet, PLAYER) && may_go_for(senses, p.id))
                .min_by(|a, b| distance_sq(feet, a.feet).total_cmp(&distance_sq(feet, b.feet)))
                .map(|p| (p.id, MEMORY))
        };
        // The mobs near come nearest first.
        let prey = || {
            let hunted = |kind: &str| self.guard.hunts.contains(&kind);
            seen(senses, hunted).next().map(|m| (m.id, MEMORY))
        };
        // A player near its young comes before its prey.
        self.at = kept
            .filter(|&(id, _)| player(id).is_some())
            .or_else(|| guards.then(comes).flatten())
            .or(kept)
            .or_else(prey);
        self.at.map(|(id, _)| id)
    }
}
