//! Whom an amphibian goes for, and when it bites them.

use orewyn::chunks::mobs::{MobSenses, MobTarget, MobWorld};
use orewyn::mobs::block_of;

use super::Amphibian;

/// The blocks within which it starts a hunt.
const SIGHT: f64 = 8.0;
/// The speed modifier of swimming after its prey.
pub(super) const CHASE: f32 = 1.2;
/// The ticks before it hunts again, and after which it gives up what it cannot reach.
const REST: u32 = 2_400;
const PATIENCE: u32 = 200;
/// The ticks between two bites, and how far past its own box it reaches.
const COOLDOWN: u32 = 20;
const REACH: f64 = 1.1;

/// The hunt of one mob.
#[derive(Debug, Default)]
pub(super) struct Hunt {
    prey: Option<u128>,
    /// The ticks since it last reached its prey.
    short: u32,
    rest: u32,
    wait: u32,
}

fn distance_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum()
}

impl Hunt {
    /// The nearest in water that it may go for now.
    fn find(&self, kind: &Amphibian, senses: &MobSenses<'_>, world: &dyn MobWorld) -> Option<u128> {
        let feet = senses.feet;
        let wanted = |name: &str| {
            kind.hates.contains(&name) || (self.rest == 0 && kind.hunts.contains(&name))
        };
        // The mobs near come nearest first.
        senses
            .near
            .iter()
            .find(|m| {
                wanted(&m.kind)
                    && distance_sq(feet, m.feet) <= SIGHT * SIGHT
                    && world.water(block_of(m.feet))
            })
            .map(|m| m.id)
    }

    /// One tick: whom it goes for, where they are, and whether it bites them.
    pub(super) fn tick(
        &mut self,
        kind: &Amphibian,
        senses: &MobSenses<'_>,
        world: &dyn MobWorld,
    ) -> (MobTarget, Option<[f64; 3]>, bool) {
        self.rest = self.rest.saturating_sub(1);
        self.wait = self.wait.saturating_sub(1);
        let was = self.prey;
        let seen = |id| senses.near.iter().find(|m| m.id == id).map(|m| m.feet);
        let mut at = self.prey.and_then(seen);
        if was.is_some() && (at.is_none() || self.short > PATIENCE) {
            (self.prey, self.rest, at) = (None, REST, None);
        }
        if self.prey.is_none() && !senses.in_love {
            self.prey = self.find(kind, senses, world);
            (at, self.short) = (self.prey.and_then(seen), 0);
        }
        let target = match self.prey {
            Some(id) => MobTarget::Entity(id),
            None if was.is_some() => MobTarget::Nobody,
            None => MobTarget::Keep,
        };
        let Some(to) = at else {
            return (target, None, false);
        };
        let near = f64::from(senses.size[0]) / 2.0 + REACH;
        let reaches = (to[0] - senses.feet[0]).abs() < near
            && (to[2] - senses.feet[2]).abs() < near
            && (to[1] - senses.feet[1]).abs() < 1.0;
        self.short = if reaches { 0 } else { self.short + 1 };
        let bites = reaches && self.wait == 0;
        if bites {
            self.wait = COOLDOWN;
        }
        (target, at, bites)
    }
}
