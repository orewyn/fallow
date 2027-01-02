//! Bamboo: a shoot turns into a stalk that grows up to 16 blocks, with leaves at the top.

use alloc::vec::Vec;
use orewyn::chunks::behaviour::{Pos, Side};
use orewyn::chunks::ticks::Reaction;

use super::{Cx, Dice, Growth, destroyed, later, set};
use fallow_world_gen::features::State;
use fallow_world_gen::running::World;

const BAMBOO: &str = "minecraft:bamboo";

pub(crate) struct Shoot;

impl Growth for Shoot {
    fn random(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        let above = Side::Up.from(cx.pos);
        if !dice.one_in(3) || !cx.empty(above) || cx.brightness(above) < 9 {
            return Reaction::default();
        }
        let stalk = cx.w.with(cx.default_of(BAMBOO), "leaves", "small");
        cx.grow(vec![(above, stalk)])
    }
}

pub(crate) struct Stalk;

impl Growth for Stalk {
    fn ticks(&self, w: &World<'_>, state: State) -> bool {
        w.prop(state, "stage") == "0"
    }

    fn random(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        let above = Side::Up.from(cx.pos);
        if !dice.one_in(3) || !cx.empty(above) || cx.brightness(above) < 9 {
            return Reaction::default();
        }
        let height = cx.run(Side::Down, 16) + 1;
        if height >= 16 {
            return Reaction::default();
        }
        grow(cx, dice, height)
    }

    // A stalk under an older one takes its age.
    fn shaped(&self, cx: Cx<'_>) -> Reaction {
        let above = cx.at(Side::Up.from(cx.pos));
        let older =
            cx.w.name(above) == BAMBOO && cx.w.prop(above, "age") > cx.w.prop(cx.state, "age");
        let mut out = later(cx, self.wants_tick(cx));
        if older {
            out.blocks = set(vec![(cx.pos, cx.w.with(cx.state, "age", "1"))]).blocks;
        }
        out
    }

    fn wants_tick(&self, cx: Cx<'_>) -> Option<u32> {
        (!bamboo_stands(&cx.w, cx.pos)).then_some(1)
    }

    fn scheduled(&self, cx: Cx<'_>, _: &mut Dice<'_>) -> Reaction {
        if bamboo_stands(&cx.w, cx.pos) {
            Reaction::default()
        } else {
            destroyed(cx)
        }
    }
}

/// A new top, and the leaves move up with it.
pub(super) fn grow(cx: Cx<'_>, dice: &mut Dice<'_>, height: u32) -> Reaction {
    let one: Pos = Side::Down.from(cx.pos);
    let two = Side::Down.from(one);
    let below = cx.at(one);
    let two_below = cx.at(two);
    let is_bamboo = |s: State| cx.w.name(s) == BAMBOO;
    let mut moved = Vec::new();
    let leaves = if !is_bamboo(below) || cx.w.prop(below, "leaves") == "none" {
        "small"
    } else {
        if is_bamboo(two_below) {
            moved.push((one, cx.w.with(below, "leaves", "small")));
            moved.push((two, cx.w.with(two_below, "leaves", "none")));
        }
        "large"
    };
    let thick = cx.w.prop(cx.state, "age") == "1" || is_bamboo(two_below);
    let done = (height >= 11 && dice.chance(0.25)) || height == 15;
    let mut top = cx.default_of(BAMBOO);
    top = cx.w.with(top, "age", if thick { "1" } else { "0" });
    top = cx.w.with(top, "leaves", leaves);
    top = cx.w.with(top, "stage", if done { "1" } else { "0" });
    let mut blocks = vec![(Side::Up.from(cx.pos), top)];
    blocks.extend(moved);
    cx.grow(blocks)
}

/// Whether the block below `pos` holds bamboo.
fn bamboo_stands(w: &World<'_>, pos: Pos) -> bool {
    w.tagged(w.get(Side::Down.from(pos)), "supports_bamboo")
}
