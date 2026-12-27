//! `end_island`: a cone of end stone below the origin.

use super::Ctx;
use crate::random::RandomSource;

/// Places the feature.
pub(super) fn place(ctx: &mut Ctx, origin: [i32; 3]) -> bool {
    let Some(stone) = ctx
        .region
        .shared
        .registry
        .default_state("minecraft:end_stone")
    else {
        return false;
    };
    let [x, y, z] = origin;
    let (random, region) = (&mut ctx.random, &mut ctx.region);
    fallow_end::island(
        |bound| random.next_int_bounded(bound),
        |[dx, dy, dz]| {
            region.set(x + dx, y + dy, z + dz, stone);
        },
    );
    true
}
