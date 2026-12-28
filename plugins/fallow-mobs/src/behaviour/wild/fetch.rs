//! Walking to a loose item and carrying it off. One that would rather eat than keep what it
//! holds throws that away for food.

use orewyn::mobs::goals::{Flag, Flags, Goal};

use super::super::{Body, Wanted};

/// The blocks to the sides and up within which it takes an item.
const REACH: [f64; 2] = [1.0, 1.0];
/// How far ahead it throws what it drops.
const THROW: f64 = 2.0;

pub(in crate::behaviour) struct Fetch {
    eats: &'static [&'static str],
    speed: f32,
}

impl Fetch {
    pub(in crate::behaviour) const fn new(eats: &'static [&'static str], speed: f32) -> Self {
        Self { eats, speed }
    }

    /// Whether it goes for the item that it sees.
    fn wants(&self, body: &Body) -> bool {
        let food = |item: &str| self.eats.contains(&item);
        body.woods.item.as_ref().is_some_and(|found| {
            body.woods
                .held
                .as_deref()
                .is_none_or(|held| !food(held) && food(&found.item))
        })
    }
}

/// The point ahead of a mob that faces `yaw`.
pub(in crate::behaviour) fn ahead([x, y, z]: [f64; 3], yaw: f32) -> [f64; 3] {
    let turned = f64::from(yaw).to_radians();
    let (sin, cos) = (libm::sin(turned), libm::cos(turned));
    [x - sin * THROW, y, z + cos * THROW]
}

impl Goal<Body> for Fetch {
    fn flags(&self) -> Flags {
        Flags::of(&[Flag::Move])
    }

    fn can_use(&mut self, body: &mut Body) -> bool {
        self.wants(body)
    }

    fn can_continue(&mut self, body: &mut Body) -> bool {
        self.wants(body)
    }

    fn tick(&mut self, body: &mut Body) {
        let Some(found) = &body.woods.item else {
            return;
        };
        let (id, at) = (found.id, found.feet);
        let [side, height] = REACH;
        let off = |i: usize| (at[i] - body.feet[i]).abs();
        if off(0) <= side && off(1) <= height && off(2) <= side {
            if body.woods.held.is_some() {
                body.woods.throw = Some(ahead(body.feet, body.woods.yaw));
            }
            body.woods.take = Some(id);
        }
        body.wanted = Some(Wanted::Follow(at, self.speed));
    }

    fn stop(&mut self, body: &mut Body) {
        body.wanted = Some(Wanted::Stay);
    }
}
