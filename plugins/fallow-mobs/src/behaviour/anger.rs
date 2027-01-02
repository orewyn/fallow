//! Going for whom it is angry at, as vanilla does: it runs after them and bites once a second what
//! it reaches. Whom it is angry at, and for how long, is in [`grudge`](super::grudge).
//!
//! `ponytail:` it does not leap at its target, and it bites through a corner that hides its target.
//! Upgrade path: the leap, and a ray from its eyes.

use orewyn::mobs::goals::{Flag, Flags, Goal};

use super::volley::BITES_WITHIN_SQ;
use super::{Body, Wanted};

/// The ticks between two bites.
const COOLDOWN: u32 = 20;
/// How far past its own box it reaches to the sides.
const REACH: f64 = 0.828_285_7;
/// How near its target one that rears up starts to wait for its bite, past a player's width.
const REARS_WITHIN: f64 = 3.0;
/// The ticks before a bite for which it stands.
const REARS_FOR: u32 = 10;
/// The half width and the height of a player.
const PLAYER: [f64; 2] = [0.3, 1.8];
/// A player's eyes are this high.
const EYES: f64 = 1.62;

pub(super) struct Attack {
    pub(super) speed: f32,
    /// It shoots, so it stands still while it sees its target beyond its bite.
    pub(super) shoots: bool,
}

impl Goal<Body> for Attack {
    fn flags(&self) -> Flags {
        Flags::of(&[Flag::Move, Flag::Look])
    }

    fn can_use(&mut self, body: &mut Body) -> bool {
        body.target.is_some()
    }

    fn can_continue(&mut self, body: &mut Body) -> bool {
        body.target.is_some()
    }

    fn start(&mut self, body: &mut Body) {
        body.attacking = true;
    }

    fn stop(&mut self, body: &mut Body) {
        body.attacking = false;
        body.wanted = Some(Wanted::Stay);
        body.look = None;
    }

    fn every_tick(&self) -> bool {
        true
    }

    fn tick(&mut self, body: &mut Body) {
        let Some(at) = body.target else {
            return;
        };
        body.look = Some([at.x, at.y + EYES, at.z].into());
        let holds = self.shoots && body.sees_target && body.distance_sq(at) >= BITES_WITHIN_SQ;
        body.wanted = Some(if holds {
            Wanted::Stay
        } else {
            Wanted::Follow(at, self.speed)
        });
    }
}

/// The wait for the next bite of an attacker.
#[derive(Default)]
pub(super) struct Jaws {
    wait: u32,
    /// It rears up before it bites: the wait runs only near its target.
    rears: bool,
}

impl Jaws {
    pub(super) fn new(rears: bool) -> Self {
        Self { wait: 0, rears }
    }

    /// Whether it stands on its hind legs, after the [`tick`](Self::tick) of this tick.
    pub(super) fn rearing(&self, body: &Body) -> bool {
        self.rears && self.wait <= REARS_FOR && Self::near(body)
    }

    fn near(body: &Body) -> bool {
        let near = 2.0 * PLAYER[0] + REARS_WITHIN;
        let target = body.target.filter(|_| body.attacking);
        target.is_some_and(|at| body.distance_sq(at) < near * near)
    }

    /// Whether a mob of the `size` bites in this tick.
    pub(super) fn tick(&mut self, body: &Body, size: [f32; 3]) -> bool {
        self.wait = self.wait.saturating_sub(1);
        if self.rears && !Self::near(body) {
            self.wait = COOLDOWN;
        }
        let [width, height, _] = size.map(f64::from);
        let Some(at) = body.target.filter(|_| body.attacking && self.wait == 0) else {
            return false;
        };
        let near = width / 2.0 + REACH + PLAYER[0];
        let feet = body.feet;
        let reaches = (at.x - feet.x).abs() < near
            && (at.z - feet.z).abs() < near
            && at.y < feet.y + height
            && feet.y < at.y + PLAYER[1];
        // One that rears up and waited in vain waits again.
        if reaches || (self.rears && self.wait == 0) {
            self.wait = COOLDOWN;
        }
        reaches
    }
}
