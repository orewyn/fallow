//! Where a mob can stand.

use orewyn::chunks::mobs::MobWorld;
use orewyn::chunks::{BlockPos, Vec3};

/// Where a mob stands at or above `at`: on a solid block, out of water.
pub(super) fn standing(world: &dyn MobWorld, BlockPos { x, y, z }: BlockPos) -> Option<BlockPos> {
    let y = (y..y + 8).find(|&y| !world.solid([x, y, z].into()))?;
    (world.solid([x, y - 1, z].into()) && !world.water([x, y, z].into()))
        .then_some([x, y, z].into())
}

/// Whether a mob that jumps to `at` lands on a solid block, with two blocks of air.
fn room(world: &dyn MobWorld, BlockPos { x, y, z }: BlockPos) -> bool {
    let free = |y| !world.solid([x, y, z].into()) && !world.water([x, y, z].into());
    world.solid([x, y - 1, z].into()) && free(y) && free(y + 1)
}

/// The first of the places that has room, and the middle of its floor.
pub(super) fn landing(world: &dyn MobWorld, places: &[BlockPos]) -> Option<Vec3> {
    let BlockPos { x, y, z } = places.iter().copied().find(|&at| room(world, at))?;
    Some([f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5].into())
}
