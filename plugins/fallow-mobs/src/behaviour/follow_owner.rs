//! Staying with its owner, as vanilla does: from some blocks away it goes to them until it is
//! near, and from 12 it jumps to a place near them.

use alloc::vec::Vec;
use orewyn::chunks::{BlockPos, Vec3};

use super::block_of;
use orewyn::mobs::goals::{Flag, Flags, Goal, reduced_tick_delay};

use super::{Body, Wanted};

/// The blocks at which one that names none sets off and stops.
const FOLLOWS: [f64; 2] = [10.0, 2.0];
const TELEPORT: f64 = 12.0;
const SPEED: f32 = 1.0;
/// The ticks between two looks at where the owner went.
const REPATH: u32 = 10;
/// The places that it tries to jump to: up to 3 blocks to each side of the owner, but not
/// within 1 of them, and 1 up or down.
const TRIES: usize = 10;

pub(super) struct FollowOwner {
    start: f64,
    stop: f64,
    wait: u32,
}

impl FollowOwner {
    /// One that sets off and stops at the blocks of `follows`.
    pub(super) fn new(follows: Option<[f64; 2]>) -> Self {
        let [start, stop] = follows.unwrap_or(FOLLOWS);
        Self {
            start,
            stop,
            wait: 0,
        }
    }
}

impl Goal<Body> for FollowOwner {
    fn flags(&self) -> Flags {
        Flags::of(&[Flag::Move, Flag::Look])
    }

    fn can_use(&mut self, body: &mut Body) -> bool {
        let far = |at| body.distance_sq(at) >= self.start * self.start;
        !body.sitting && body.owner.is_some_and(far)
    }

    fn can_continue(&mut self, body: &mut Body) -> bool {
        let far = |at| body.distance_sq(at) > self.stop * self.stop;
        !body.sitting && body.owner.is_some_and(far)
    }

    fn start(&mut self, _: &mut Body) {
        self.wait = 0;
    }

    fn stop(&mut self, body: &mut Body) {
        body.wanted = Some(Wanted::Stay);
        body.look = None;
    }

    fn tick(&mut self, body: &mut Body) {
        let Some(owner) = body.owner else {
            return;
        };
        let teleports = body.distance_sq(owner) >= TELEPORT * TELEPORT;
        if !teleports {
            // A player's eyes are this high.
            body.look = Some([owner.x, owner.y + 1.62, owner.z].into());
        }
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        self.wait = reduced_tick_delay(REPATH);
        body.wanted = Some(if teleports {
            Wanted::Teleport(places(body, owner))
        } else {
            Wanted::Follow(owner, SPEED)
        });
    }
}

fn places(body: &mut Body, owner: Vec3) -> Vec<BlockPos> {
    let BlockPos { x, y, z } = block_of(owner);
    let mut places = Vec::new();
    for _ in 0..TRIES {
        let dx = body.random.next_between(-3, 3);
        let dz = body.random.next_between(-3, 3);
        if dx.abs() >= 2 || dz.abs() >= 2 {
            let dy = body.random.next_between(-1, 1);
            places.push([x + dx, y + dy, z + dz].into());
        }
    }
    places
}
