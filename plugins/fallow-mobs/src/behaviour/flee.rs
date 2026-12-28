//! Running from a player near by, as vanilla does: to a block farther from them. Nobody in
//! creative mode or in a peaceful world frightens, and nobody frightens a tamed one.
//!
//! `ponytail:` it takes its speed as it sets off, and it sees through walls, where vanilla needs a line of sight. Upgrade path: the
//! sight of players as mobs' senses.

use alloc::vec::Vec;

use orewyn::mobs::block_of;
use orewyn::mobs::goals::{Flag, Flags, Goal};

use super::{Body, Wanted};

/// The blocks within which a player is near, so that a shy one runs faster.
const CLOSE: f64 = 7.0;
/// The blocks above and below within which they do.
const HEIGHT: f64 = 3.0;
/// The blocks to each side, and up and down.
const RADIUS: [i32; 2] = [16, 7];
const TRIES: usize = 10;

pub(super) struct Flee {
    /// The blocks within which a player frightens.
    range: f64,
    /// The speed modifiers with a player farther than [`CLOSE`] and nearer.
    speeds: [f32; 2],
    from: [f64; 3],
    /// It runs from the danger that a wild one senses, and not from any player.
    wild: bool,
}

impl Flee {
    pub(super) const fn new(range: f64, speeds: [f32; 2]) -> Self {
        Self {
            range,
            speeds,
            from: [0.0; 3],
            wild: false,
        }
    }

    /// Runs from what its [`Woods`](super::wild::Woods) say is a danger.
    pub(super) const fn from_danger(speeds: [f32; 2]) -> Self {
        Self {
            wild: true,
            ..Self::new(0.0, speeds)
        }
    }
}

impl Goal<Body> for Flee {
    fn flags(&self) -> Flags {
        Flags::of(&[Flag::Move])
    }

    fn can_use(&mut self, body: &mut Body) -> bool {
        if self.wild {
            let danger = body.woods.danger;
            return danger.map(|at| self.from = at).is_some();
        }
        let y = body.feet[1];
        let level = |at: [f64; 3]| (at[1] - y).abs() <= HEIGHT;
        let near = body
            .nearest(self.range, |p| !body.tamed && !p.harmless && level(p.feet))
            .map(|p| p.feet);
        near.map(|at| self.from = at).is_some()
    }

    fn can_continue(&mut self, body: &mut Body) -> bool {
        body.walking
    }

    fn start(&mut self, body: &mut Body) {
        let [x, y, z] = block_of(body.feet);
        let [side, height] = RADIUS;
        let from = block_of(self.from);
        let far =
            |[a, _, c]: [i32; 3]| i64::from(a - from[0]).pow(2) + i64::from(c - from[2]).pow(2);
        let here = far([x, y, z]);
        let targets: Vec<[i32; 3]> = (0..TRIES * 3)
            .map(|_| {
                let mut near = |r: i32| body.random.next_between(-r, r);
                [x + near(side), y + near(height), z + near(side)]
            })
            .filter(|&t| far(t) > here)
            .take(TRIES)
            .collect();
        body.walking = !targets.is_empty();
        let close = body.distance_sq(self.from) < CLOSE * CLOSE;
        let [far_off, near] = self.speeds;
        let speed = if close { near } else { far_off };
        body.wanted = Some(Wanted::Stroll(targets, speed));
    }

    fn stop(&mut self, body: &mut Body) {
        body.wanted = Some(Wanted::Stay);
    }
}
