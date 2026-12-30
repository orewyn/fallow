//! Flying about, as vanilla does: now and then, when it has arrived, to a place a little above the
//! ground.
//!
//! `ponytail:` any way from where it is, where vanilla prefers where the bee looks and, far
//! from its hive or its flower, the way back, and now and then heads for the floor itself.
//! Upgrade path: hives (Fallow#276).

use alloc::vec::Vec;
use orewyn::chunks::BlockPos;

use super::block_of;
use orewyn::chunks::mobs::MobWorld;
use orewyn::mobs::goals::{Flag, Flags, Goal};

use super::{Body, Wanted};

/// One chance in this many ticks that it sets off.
const INTERVAL: u32 = 10;
/// The blocks to each side.
const SIDE: i32 = 8;
/// The blocks above and below in which ground is looked for.
const DEPTH: i32 = 7;
/// The most blocks above the lowest air over the ground that it heads for.
const HEIGHT: i32 = 3;
const TRIES: usize = 10;

pub(super) struct Hover;

impl Goal<Body> for Hover {
    fn flags(&self) -> Flags {
        Flags::of(&[Flag::Move])
    }

    fn can_use(&mut self, body: &mut Body) -> bool {
        !body.walking && body.chance(INTERVAL)
    }

    fn can_continue(&mut self, body: &mut Body) -> bool {
        body.walking
    }

    fn start(&mut self, body: &mut Body) {
        let BlockPos { x, y, z } = block_of(body.feet);
        let targets = (0..TRIES)
            .map(|_| {
                let mut near = |r: i32| body.random.next_between(-r, r);
                let at = BlockPos::new(x + near(SIDE), y, z + near(SIDE));
                (at, body.random.next_between(1, HEIGHT))
            })
            .collect::<Vec<_>>();
        body.wanted = Some(Wanted::Hover(targets));
        body.walking = true;
    }

    fn stop(&mut self, body: &mut Body) {
        body.wanted = Some(Wanted::Stay);
    }
}

/// The place in the air that the first good one of `targets` stands for.
pub(super) fn spot(world: &dyn MobWorld, targets: &[(BlockPos, i32)]) -> Option<BlockPos> {
    let air = |x, y, z| {
        let at = BlockPos::new(x, y, z);
        !world.solid(at) && !world.water(at)
    };
    let above_ground = targets.iter().find_map(|&(BlockPos { x, y, z }, height)| {
        let ground = (y - DEPTH..y + DEPTH)
            .rev()
            .find(|&at| world.solid(BlockPos::new(x, at, z)) && air(x, at + 1, z))?;
        // Up from the first air, and short of a ceiling.
        let free = ground + 1;
        let above = (free + 1..=free + height).take_while(|&at| air(x, at, z));
        Some(BlockPos::new(x, above.last().unwrap_or(free), z))
    });
    // High up with no ground in reach, it comes down a little.
    above_ground.or_else(|| {
        let mut below = targets
            .iter()
            .map(|&(at, _)| BlockPos { y: at.y - 2, ..at });
        below.find(|&BlockPos { x, y, z }| air(x, y, z))
    })
}
