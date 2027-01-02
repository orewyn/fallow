//! Running from a player or a shunned mob near by, as vanilla does: to a block farther from them. Nobody in
//! creative mode or in a peaceful world frightens, and nobody frightens a tamed one.
//!
//! `ponytail:` it takes its speed as it sets off, and it sees through walls, where vanilla needs a line of sight. Upgrade path: the
//! sight of players as mobs' senses.

use alloc::vec::Vec;
use orewyn::chunks::{BlockPos, Vec3};

use super::block_of;
use orewyn::mobs::goals::{Flag, Flags, Goal};

use super::{Body, Wanted};

/// The blocks within which a player is near, so that a shy one runs faster.
const CLOSE: f64 = 7.0;
/// The blocks within which a mob that it shuns frightens.
const SHUNNED: f64 = 6.0;
/// The blocks above and below within which they do.
const HEIGHT: f64 = 3.0;
/// The blocks to each side, and up and down.
const RADIUS: [i32; 2] = [16, 7];
const TRIES: usize = 10;

/// What a [`Flee`] runs from.
#[derive(Clone, Copy)]
enum Source {
    /// Any player that frightens.
    Players,
    /// The danger that a wild one senses.
    Danger,
    /// The mobs that its kind shuns.
    Shunned,
    /// The blocks that its kind shuns.
    Blocks,
}

pub(super) struct Flee {
    /// The blocks within which a player frightens.
    range: f64,
    /// The speed modifiers with a player farther than [`CLOSE`] and nearer.
    speeds: [f32; 2],
    from: Vec3,
    /// What it runs from.
    source: Source,
}

impl Flee {
    pub(super) const fn new(range: f64, speeds: [f32; 2]) -> Self {
        Self {
            range,
            speeds,
            from: Vec3::new(0.0, 0.0, 0.0),
            source: Source::Players,
        }
    }

    /// Runs from what its [`Woods`](super::wild::Woods) say is a danger.
    pub(super) const fn from_danger(speeds: [f32; 2]) -> Self {
        Self {
            source: Source::Danger,
            ..Self::new(0.0, speeds)
        }
    }

    /// Running at `speed` from the mobs that its kind shuns.
    pub(super) const fn feared(speed: f32) -> Self {
        let mut flee = Self::new(SHUNNED, [speed; 2]);
        flee.source = Source::Shunned;
        flee
    }
}

impl Flee {
    /// Running at `speed` from the blocks that its kind shuns.
    pub(super) const fn from_blocks(speed: f32) -> Self {
        let mut flee = Self::new(0.0, [speed; 2]);
        flee.source = Source::Blocks;
        flee
    }
}

impl Goal<Body> for Flee {
    fn flags(&self) -> Flags {
        Flags::of(&[Flag::Move])
    }

    fn can_use(&mut self, body: &mut Body) -> bool {
        let y = body.feet.y;
        let level = |at: Vec3| (at.y - y).abs() <= HEIGHT;
        let near = match self.source {
            Source::Danger => body.woods.danger,
            Source::Shunned => {
                let close = |at: Vec3| body.distance_sq(at) <= self.range * self.range;
                let shunned = body.feared.iter().copied();
                let shunned = shunned.filter(|&at| close(at) && level(at));
                shunned.min_by(|&a, &b| body.distance_sq(a).total_cmp(&body.distance_sq(b)))
            }
            Source::Blocks => body
                .shunned
                .iter()
                .copied()
                .min_by(|&a, &b| body.distance_sq(a).total_cmp(&body.distance_sq(b))),
            Source::Players => body
                .nearest(self.range, |p| !body.tamed && !p.harmless && level(p.feet))
                .map(|p| p.feet),
        };
        near.map(|at| self.from = at).is_some()
    }

    fn can_continue(&mut self, body: &mut Body) -> bool {
        body.walking
    }

    fn start(&mut self, body: &mut Body) {
        let from = block_of(self.from);
        let far = |BlockPos { x: a, z: c, .. }: BlockPos| {
            i64::from(a - from.x).pow(2) + i64::from(c - from.z).pow(2)
        };
        let here = far(block_of(body.feet));
        let targets: Vec<BlockPos> = (0..TRIES * 3)
            .map(|_| body.block_near(RADIUS))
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
