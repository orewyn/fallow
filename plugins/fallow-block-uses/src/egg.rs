//! How the dragon egg jumps away from a hand that clicks or punches it.

use orewyn::prelude::*;

/// How often it looks for a free place.
const TRIES: u32 = 1000;
/// How far it jumps sideways and up or down, less one.
const ACROSS: u64 = 16;
const UP: u64 = 8;
/// The level event of the particles along the way.
const TRAIL: i32 = 2015;

/// The offset of one try: the difference of two rolls, so small jumps are likelier.
fn offset(random: &mut Random, bound: u64) -> i32 {
    let one = i32::try_from(random.below(bound)).unwrap_or(0);
    let other = i32::try_from(random.below(bound)).unwrap_or(0);
    one - other
}

/// The jump as vanilla packs it for the client's particles.
fn trail(from: BlockPos, to: BlockPos) -> i32 {
    let shifted = |a: i32, b: i32| (b - a + 128) & 0xff;
    shifted(from.x, to.x) << 16 | shifted(from.y, to.y) << 8 | shifted(from.z, to.z)
}

/// Moves the block at `at` as a dragon egg moves: to a free place nearby that has something
/// under it, with a trail. Returns whether it found one. It moves whatever block is there, so
/// another plugin can let a block of its own jump.
///
/// # Errors
///
/// When the host refuses a read or a change.
pub fn jump(ctx: &mut Ctx, world: WorldHandle, at: BlockPos) -> Result<bool, Error> {
    let Some(block) = ctx.block(world, at)? else {
        return Ok(false);
    };
    let air = ctx.block_state("minecraft:air")?;
    let id = [at.x, at.y, at.z]
        .iter()
        .fold(0_u64, |id, &v| id << 21 ^ u64::from(v.cast_unsigned()));
    let mut random = ctx.random(id);
    for _ in 0..TRIES {
        let x = at.x + offset(&mut random, ACROSS);
        let y = at.y + offset(&mut random, UP);
        let z = at.z + offset(&mut random, ACROSS);
        let to = BlockPos::new(x, y, z);
        let free = ctx.block(world, to)? == Some(air);
        let held = free && {
            let below = ctx.block(world, BlockPos::new(x, y - 1, z))?;
            below.is_some_and(|state| state != air)
        };
        if held {
            ctx.set_blocks(world, &[(to, block), (at, air)], true)?;
            ctx.play_level_event(world, at, TRAIL, trail(at, to))?;
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_jump_is_packed_around_128_on_each_axis() {
        let from = BlockPos::new(2, 63, 0);
        assert_eq!(trail(from, from), 0x80_80_80);
        assert_eq!(trail(from, BlockPos::new(1, 65, -3)), 0x7f_82_7d);
    }
}
