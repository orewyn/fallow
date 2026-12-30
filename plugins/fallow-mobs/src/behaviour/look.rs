//! Looking, as vanilla does.

use core::f64::consts::TAU;
use orewyn::chunks::Vec3;

use orewyn::mobs::goals::{Flag, Flags, Goal, reduced_tick_delay};

use super::Body;

/// The blocks within which a player draws the eyes of most mobs.
pub(super) const RANGE: f64 = 6.0;
/// One chance in this many ticks, for both goals.
const ONE_IN: u32 = 50;

/// At a player near, for 40 to 80 ticks.
pub(super) struct AtPlayer {
    range: f64,
    who: Option<u128>,
    ticks: u32,
}

impl AtPlayer {
    pub(super) const fn new(range: f64) -> Self {
        Self {
            range,
            who: None,
            ticks: 0,
        }
    }
}

impl Goal<Body> for AtPlayer {
    fn flags(&self) -> Flags {
        Flags::of(&[Flag::Look])
    }

    fn can_use(&mut self, body: &mut Body) -> bool {
        if !body.chance(ONE_IN) {
            return false;
        }
        self.who = body.nearest(self.range, |_| true).map(|p| p.id);
        self.who.is_some()
    }

    fn can_continue(&mut self, body: &mut Body) -> bool {
        let near = self.who.and_then(|id| body.player(id));
        self.ticks > 0 && near.is_some_and(|p| body.distance_sq(p.feet) <= self.range * self.range)
    }

    fn start(&mut self, body: &mut Body) {
        self.ticks = reduced_tick_delay(40 + body.random.next_below(40));
    }

    fn stop(&mut self, body: &mut Body) {
        (self.who, body.look) = (None, None);
    }

    fn tick(&mut self, body: &mut Body) {
        let near = self.who.and_then(|id| body.player(id));
        body.look = near.map(|p| Vec3::new(p.feet.x, p.eye_y, p.feet.z));
        self.ticks = self.ticks.saturating_sub(1);
    }
}

/// Somewhere at its own height, for 20 to 40 ticks.
#[derive(Default)]
pub(super) struct Around {
    towards: [f64; 2],
    ticks: u32,
}

impl Goal<Body> for Around {
    fn flags(&self) -> Flags {
        Flags::of(&[Flag::Move, Flag::Look])
    }

    fn can_use(&mut self, body: &mut Body) -> bool {
        body.chance(ONE_IN)
    }

    fn can_continue(&mut self, _: &mut Body) -> bool {
        self.ticks > 0
    }

    fn start(&mut self, body: &mut Body) {
        let angle = TAU * f64::from(body.random.next_below(3600)) / 3600.0;
        self.towards = [libm::cos(angle), libm::sin(angle)];
        self.ticks = 20 + body.random.next_below(20);
    }

    fn stop(&mut self, body: &mut Body) {
        body.look = None;
    }

    fn every_tick(&self) -> bool {
        true
    }

    fn tick(&mut self, body: &mut Body) {
        let Vec3 { x, z, .. } = body.feet;
        body.look = Some([x + self.towards[0], body.eye_y, z + self.towards[1]].into());
        self.ticks = self.ticks.saturating_sub(1);
    }
}

/// An angle in degrees, from -180 to 180.
pub(super) fn wrap(degrees: f32) -> f32 {
    let turned = libm::fmodf(degrees + 180.0, 360.0);
    if turned < 0.0 {
        turned + 180.0
    } else {
        turned - 180.0
    }
}
