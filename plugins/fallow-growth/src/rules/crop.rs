//! Crops on farmland and the other plants that only grow older.

use orewyn::chunks::behaviour::{Pos, Side};
use orewyn::chunks::ticks::Reaction;

use alloc::vec::Vec;

use super::{Cx, Dice, Growth, off};
use fallow_world_gen::features::State;
use fallow_world_gen::running::World;

/// More for farmland around, wet farmland most, halved when the same
/// crop is planted in a block and not in rows.
// complexity: 21, from before the limit (#1446)
pub(super) fn growth_speed(cx: Cx<'_>) -> f32 {
    let below = Side::Down.from(cx.pos);
    let mut speed = 1.0;
    for dx in -1..=1 {
        for dz in -1..=1 {
            let ground = cx.at(off(below, dx, 0, dz));
            let mut gives = 0.0;
            if cx.w.tagged(ground, "grows_crops") {
                gives = if cx.number(ground, "moisture") > 0 {
                    3.0
                } else {
                    1.0
                };
            }
            if dx != 0 || dz != 0 {
                gives /= 4.0;
            }
            speed += gives;
        }
    }
    let same = |dx, dz| cx.w.same_block(cx.at(off(cx.pos, dx, 0, dz)), cx.state);
    let in_row = same(-1, 0) || same(1, 0);
    let across = same(0, -1) || same(0, 1);
    let diagonal = || same(-1, -1) || same(1, -1) || same(1, 1) || same(-1, 1);
    if (in_row && across) || diagonal() {
        speed /= 2.0;
    }
    speed
}

/// Whether the roll of a crop with this growth speed succeeds.
pub(super) fn grows(cx: Cx<'_>, dice: &mut Dice<'_>) -> bool {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "vanilla's cast of a positive float"
    )]
    let bound = (25.0 / growth_speed(cx)) as u32 + 1;
    dice.one_in(bound)
}

/// The age at which a crop stops.
pub(super) fn max_age(cx: Cx<'_>) -> u32 {
    match cx.w.name(cx.state) {
        "minecraft:beetroots" => 3,
        "minecraft:torchflower_crop" => 2,
        _ => 7,
    }
}

/// The state of the crop at `age`: a torchflower crop of age 2 is the flower.
pub(super) fn at_age(cx: Cx<'_>, age: u32) -> State {
    if cx.w.name(cx.state) == "minecraft:torchflower_crop" && age == 2 {
        cx.default_of("minecraft:torchflower")
    } else {
        cx.set_number(cx.state, "age", age)
    }
}

/// The blocks of a pitcher crop one step older, whose lower half `lower` is; `None` where it
/// cannot grow.
pub(super) fn older_pitcher(lower: Cx<'_>) -> Option<Vec<(Pos, State)>> {
    let age = lower.number(lower.state, "age") + 1;
    let above = Side::Up.from(lower.pos);
    let room = age < 3 || lower.empty(above) || lower.w.same_block(lower.at(above), lower.state);
    if age > 4 || lower.brightness(lower.pos) < 8 || !room {
        return None;
    }
    let next = lower.set_number(lower.state, "age", age);
    let mut blocks = vec![(lower.pos, next)];
    if age >= 3 {
        blocks.push((above, lower.w.with(next, "half", "upper")));
    }
    Some(blocks)
}

fn crop_tick(cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
    let age = cx.number(cx.state, "age");
    if cx.brightness(cx.pos) < 9 || age >= max_age(cx) || !grows(cx, dice) {
        return Reaction::default();
    }
    cx.grow(vec![(cx.pos, at_age(cx, age + 1))])
}

/// Wheat, carrots and potatoes.
pub(crate) struct Crop;

impl Growth for Crop {
    fn ticks(&self, w: &World<'_>, state: State) -> bool {
        w.prop(state, "age") != "7"
    }

    fn random(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        crop_tick(cx, dice)
    }
}

/// Beetroot and torchflowers skip one tick in three.
pub(crate) struct Slow;

impl Growth for Slow {
    fn ticks(&self, w: &World<'_>, state: State) -> bool {
        w.name(state) != "minecraft:beetroots" || w.prop(state, "age") != "3"
    }

    fn random(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        if dice.one_in(3) {
            return Reaction::default();
        }
        crop_tick(cx, dice)
    }
}

/// A pitcher crop is two blocks tall from age 3.
pub(crate) struct Pitcher;

impl Growth for Pitcher {
    fn ticks(&self, w: &World<'_>, state: State) -> bool {
        w.prop(state, "half") == "lower" && w.prop(state, "age") != "4"
    }

    fn random(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        if !grows(cx, dice) {
            return Reaction::default();
        }
        older_pitcher(cx).map_or_else(Reaction::default, |blocks| cx.grow(blocks))
    }
}

/// One step older with one chance in `bound`.
fn older(cx: Cx<'_>, dice: &mut Dice<'_>, max: u32, bound: u32) -> Reaction {
    let age = cx.number(cx.state, "age");
    if age >= max || !dice.one_in(bound) {
        return Reaction::default();
    }
    cx.grow(vec![(cx.pos, cx.set_number(cx.state, "age", age + 1))])
}

pub(crate) struct NetherWart;

impl Growth for NetherWart {
    fn ticks(&self, w: &World<'_>, state: State) -> bool {
        w.prop(state, "age") != "3"
    }

    fn random(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        older(cx, dice, 3, 10)
    }
}

pub(crate) struct Cocoa;

impl Growth for Cocoa {
    fn ticks(&self, w: &World<'_>, state: State) -> bool {
        w.prop(state, "age") != "2"
    }

    fn random(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        older(cx, dice, 2, 5)
    }
}

pub(crate) struct SweetBerry;

impl Growth for SweetBerry {
    fn ticks(&self, w: &World<'_>, state: State) -> bool {
        w.prop(state, "age") != "3"
    }

    fn random(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        if cx.brightness(Side::Up.from(cx.pos)) < 9 {
            return Reaction::default();
        }
        older(cx, dice, 3, 5)
    }
}
