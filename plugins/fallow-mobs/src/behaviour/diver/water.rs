//! Where a diver can swim, breathe and leap.

use orewyn::chunks::mobs::MobWorld;

/// How far up it looks for the surface.
const DEPTH: i32 = 16;
/// The blocks ahead that must be water under air, so that it leaves and meets water again.
const RUN: i32 = 3;

/// The top block of the water above `from`, which is in water.
pub(super) fn surface(world: &dyn MobWorld, [x, y, z]: [i32; 3]) -> [i32; 3] {
    let top = (y..y + DEPTH).find(|&y| !world.water([x, y + 1, z]));
    [x, top.unwrap_or(y + DEPTH), z]
}

fn open(world: &dyn MobWorld, at: [i32; 3]) -> bool {
    !world.water(at) && !world.solid(at)
}

/// A way to leap from `at`, the first of the four from `from` on: it is at the surface, and
/// water under air lies that way. Returns the step of one block.
pub(super) fn leap_way(world: &dyn MobWorld, [x, y, z]: [i32; 3], from: u32) -> Option<[i32; 2]> {
    const WAYS: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
    (0..4u32).find_map(|turn| {
        let way = WAYS[usize::try_from((from.wrapping_add(turn)) % 4).ok()?];
        let clear = (0..=RUN).all(|far| {
            let [x, z] = [x + way[0] * far, z + way[1] * far];
            world.water([x, y, z]) && open(world, [x, y + 1, z]) && open(world, [x, y + 2, z])
        });
        clear.then_some(way)
    })
}
