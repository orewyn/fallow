//! Where one that carries blocks takes one up or sets it down, as vanilla's
//! `EndermanTakeBlockGoal` and `EndermanLeaveBlockGoal` pick a place.

use super::block_of;
use orewyn::chunks::ticks::TickRandom;
use orewyn::chunks::{BlockPos, Vec3};

/// One tick in this many takes a block up, and one in this many sets it down.
const TAKE_ONE_IN: u32 = 20;
const LEAVE_ONE_IN: u32 = 2000;

fn place(feet: Vec3, random: &mut TickRandom, wide: f64, high: f64) -> BlockPos {
    let mut off = |span: f64| f64::from(random.next_below(1 << 20)) / f64::from(1_u32 << 20) * span;
    let x = feet.x + off(wide) - wide / 2.0;
    let y = feet.y + off(high);
    let z = feet.z + off(wide) - wide / 2.0;
    block_of(Vec3::new(x, y, z))
}

/// The block that it tries to take up in this tick, if it tries.
#[must_use]
pub fn take_at(feet: Vec3, random: &mut TickRandom) -> Option<BlockPos> {
    (random.next_below(TAKE_ONE_IN) == 0).then(|| place(feet, random, 4.0, 3.0))
}

/// The block that it tries to set its block down at in this tick, if it tries.
#[must_use]
pub fn leave_at(feet: Vec3, random: &mut TickRandom) -> Option<BlockPos> {
    (random.next_below(LEAVE_ONE_IN) == 0).then(|| place(feet, random, 2.0, 2.0))
}
