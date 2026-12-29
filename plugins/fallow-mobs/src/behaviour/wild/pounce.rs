//! Stalking a small animal, leaping at it and biting it, as vanilla's foxes do.

use orewyn::mobs::goals::{Flag, Flags, Goal};

use super::super::{Body, Wanted};

/// The speed modifiers of stalking and of the last dash.
const STALK: f32 = 0.6;
const DASH: f32 = 1.5;
/// The blocks within which it stops stalking and leaps.
const LEAP_FROM: f64 = 5.0;
/// The blocks within which it bites.
const REACH: f64 = 1.6;
/// The goal ticks between two bites.
const REST: u32 = 10;

pub(in crate::behaviour) struct Pounce {
    damage: f32,
    leapt: bool,
    rest: u32,
}

impl Pounce {
    pub(in crate::behaviour) const fn new(damage: f32) -> Self {
        Self {
            damage,
            leapt: false,
            rest: 0,
        }
    }
}

impl Goal<Body> for Pounce {
    fn flags(&self) -> Flags {
        Flags::of(&[Flag::Move, Flag::Look])
    }

    fn can_use(&mut self, body: &mut Body) -> bool {
        !body.baby && body.woods.prey.is_some()
    }

    fn can_continue(&mut self, body: &mut Body) -> bool {
        self.can_use(body)
    }

    fn start(&mut self, _: &mut Body) {
        (self.leapt, self.rest) = (false, 0);
    }

    fn tick(&mut self, body: &mut Body) {
        let Some(prey) = &body.woods.prey else {
            return;
        };
        let (id, at) = (prey.id, prey.feet);
        let far = body.distance_sq(at);
        let close = far <= LEAP_FROM * LEAP_FROM;
        body.woods.hunting = Some(id);
        body.look = Some(at);
        body.wanted = Some(Wanted::Follow(at, if close { DASH } else { STALK }));
        self.rest = self.rest.saturating_sub(1);
        if far <= REACH * REACH {
            if self.rest == 0 {
                body.woods.bite = Some(self.damage);
                self.rest = REST;
            }
        } else if close && !self.leapt && body.woods.on_ground {
            body.woods.leap = true;
            self.leapt = true;
        }
    }

    fn stop(&mut self, body: &mut Body) {
        body.woods.hunting = None;
        body.wanted = Some(Wanted::Stay);
    }
}
