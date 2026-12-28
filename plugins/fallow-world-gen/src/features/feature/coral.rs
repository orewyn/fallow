//! `coral_tree` and `coral_claw`: shapes built from a placed coral block.

use super::Ctx;
use crate::features::library::PlacedFeature;
use crate::features::placed::place_placed;
use crate::features::predicate::Dir;
use crate::features::provider::shuffle;
use crate::math::java;
use crate::random::RandomSource;

pub(super) fn tree(ctx: &mut Ctx, part: &PlacedFeature, origin: [i32; 3]) -> bool {
    let mut pos = origin;
    for _ in 0..=ctx.random.next_int_bounded(3) {
        if !place_placed(ctx, part, pos, None) {
            return true;
        }
        pos = Dir::Up.from(pos);
    }
    let top = pos;
    let branches = ctx.random.next_int_bounded(3) + 2;
    let mut directions = Dir::HORIZONTAL;
    shuffle(&mut directions, ctx.random);
    for &side in directions.iter().take(java::index(branches)) {
        let mut pos = side.from(top);
        let height = ctx.random.next_int_bounded(5) + 2;
        let mut segment = 0;
        for j in 0..height {
            if !place_placed(ctx, part, pos, None) {
                break;
            }
            segment += 1;
            pos = Dir::Up.from(pos);
            if j == 0 || (segment >= 2 && ctx.random.next_float() < 0.25) {
                pos = side.from(pos);
                segment = 0;
            }
        }
    }
    true
}

pub(super) fn claw(ctx: &mut Ctx, part: &PlacedFeature, origin: [i32; 3]) -> bool {
    if !place_placed(ctx, part, origin, None) {
        return false;
    }
    let claw = Dir::random_horizontal(ctx.random);
    let branches = ctx.random.next_int_bounded(2) + 2;
    let clockwise = claw.clockwise();
    let mut directions = [claw, clockwise, clockwise.opposite()];
    shuffle(&mut directions, ctx.random);
    for &side in directions.iter().take(java::index(branches)) {
        let sideways = ctx.random.next_int_bounded(2) + 1;
        let mut pos = side.from(origin);
        let (segment, inward) = if side == claw {
            (claw, ctx.random.next_int_bounded(3) + 2)
        } else {
            pos = Dir::Up.from(pos);
            let segment = [side, Dir::Up][java::index(ctx.random.next_int_bounded(2))];
            (segment, ctx.random.next_int_bounded(3) + 3)
        };
        for _ in 0..sideways {
            if !place_placed(ctx, part, pos, None) {
                break;
            }
            pos = segment.from(pos);
        }
        pos = Dir::Up.from(segment.opposite().from(pos));
        for _ in 0..inward {
            pos = claw.from(pos);
            if !place_placed(ctx, part, pos, None) {
                break;
            }
            if ctx.random.next_float() < 0.25 {
                pos = Dir::Up.from(pos);
            }
        }
    }
    true
}
