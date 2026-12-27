//! What one that guards its young goes for without being hurt, as vanilla does: a player near it
//! and one of its babies, and the mobs that it hunts.
//!
//! `ponytail:` it sees through walls, where vanilla needs a line of sight. Upgrade path: the
//! sight of players and mobs as mobs' senses.

use orewyn::chunks::mobs::MobSenses;

use super::grudge::may_go_for;

/// The blocks within which a player is too near a baby's guard.
const PLAYER: f64 = 10.0;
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
    at: Option<u128>,
}

fn distance_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum()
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
        let player = |id: u128, range: f64| {
            let found = senses.players.iter().find(|p| p.id == id);
            found.is_some_and(|p| near(p.feet, range)) && may_go_for(senses, id)
        };
        let kept = self.at.filter(|&id| player(id, KEEPS));
        let [side, height] = BABY;
        let guards = !senses.baby
            && senses.peers.iter().any(|p| {
                let far = |i: usize| (p.feet[i] - feet[i]).abs();
                p.baby && p.id != senses.id && far(0) <= side && far(1) <= height && far(2) <= side
            });
        let comes = || {
            let nearest = senses.players.iter().filter(|p| player(p.id, PLAYER));
            nearest
                .min_by(|a, b| distance_sq(feet, a.feet).total_cmp(&distance_sq(feet, b.feet)))
                .map(|p| p.id)
        };
        // The mobs near come nearest first.
        let prey = || {
            let hunted = |kind: &str| self.guard.hunts.contains(&kind);
            senses.near.iter().find(|m| hunted(&m.kind)).map(|m| m.id)
        };
        self.at = kept.or_else(|| guards.then(comes).flatten());
        self.at.or_else(prey)
    }
}
