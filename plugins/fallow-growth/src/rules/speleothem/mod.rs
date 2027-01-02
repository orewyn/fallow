//! Pointed dripstone, icicles and sulfur spikes: their columns grow, dripstone drips and
//! icicles melt. Orewyn places them, sets their thickness and lets them fall.

use alloc::vec::Vec;

use orewyn::chunks::behaviour::{Pos, Side};
use orewyn::chunks::ticks::{Reaction, TickPriority};

use super::{Cx, Dice, Growth};
use fallow_world_gen::features::{State, flag};

mod drip;
mod grow;

pub(crate) use drip::Cauldron;

/// What sets the three blocks apart.
#[derive(Clone, Copy)]
struct Kind {
    name: &'static str,
    /// The block above a column that lets it grow.
    grows_on: &'static str,
    /// How long growth can make a column.
    max_length: u32,
    /// Whether it grows upward from the floor below.
    stalagmites: bool,
    /// Whether two tips that meet join.
    merges: bool,
}

const DRIPSTONE: Kind = Kind {
    name: "minecraft:pointed_dripstone",
    grows_on: "minecraft:dripstone_block",
    max_length: 7,
    stalagmites: true,
    merges: true,
};

const SPIKE: Kind = Kind {
    name: "minecraft:sulfur_spike",
    grows_on: "minecraft:sulfur",
    max_length: 2,
    stalagmites: true,
    merges: true,
};

const ICICLE: Kind = Kind {
    name: "minecraft:icicle",
    grows_on: "minecraft:packed_ice",
    max_length: 4,
    stalagmites: false,
    merges: false,
};

fn kind(cx: Cx<'_>) -> Kind {
    match cx.w.name(cx.state) {
        "minecraft:sulfur_spike" => SPIKE,
        "minecraft:icicle" => ICICLE,
        _ => DRIPSTONE,
    }
}

/// The side that the tip of a speleothem points to; `None` for another block.
fn direction(cx: Cx<'_>, state: State) -> Option<Side> {
    if !cx.w.is(state, "SpeleothemBlock") {
        return None;
    }
    match cx.w.prop(state, "vertical_direction") {
        "up" => Some(Side::Up),
        "down" => Some(Side::Down),
        _ => None,
    }
}

/// Whether the state is a tip, with `merged` whether a joined tip counts.
fn is_tip(cx: Cx<'_>, state: State, merged: bool) -> bool {
    let thickness = cx.w.prop(state, "thickness");
    direction(cx, state).is_some() && (thickness == "tip" || merged && thickness == "tip_merge")
}

/// Whether a column starts here: a speleothem with nothing of its own behind.
fn starts(cx: Cx<'_>) -> bool {
    direction(cx, cx.state).is_some_and(|tip| {
        let behind = cx.at(tip.opposite().from(cx.pos));
        cx.w.name(behind) != cx.w.name(cx.state)
    })
}

fn fluid(cx: Cx<'_>, state: State) -> bool {
    cx.w.flag(state, flag::FLUID | flag::FLUID_SOURCE)
}

/// Whether a drop, and so a new stalagmite, passes a block.
// ponytail: only a full block stops it, where vanilla also stops at a part that covers the
// middle, such as a slab. Upgrade path: the collision boxes over the SDK.
fn drips_through(cx: Cx<'_>, state: State) -> bool {
    !fluid(cx, state) && !cx.w.flag(state, flag::FULL_COLLISION)
}

/// Whether an icicle at `pos` is too warm.
fn melts(cx: Cx<'_>, pos: Pos) -> bool {
    let below = Side::Down.from(pos);
    let heat = [below, Side::Down.from(below)]
        .into_iter()
        .any(|p| cx.w.tagged(cx.at(p), "melts_icicle_above"));
    cx.w.view.ultrawarm() || cx.block_light(pos) > 4 || heat
}

/// A standing icicle or a lone tip over air breaks. The others fall, which Orewyn does in
/// their scheduled tick.
fn melt(cx: Cx<'_>) -> Reaction {
    let standing = direction(cx, cx.state) == Some(Side::Up);
    let open_below = !cx.empty(Side::Down.from(cx.pos));
    if standing || is_tip(cx, cx.state, true) && open_below {
        Reaction {
            breaks: Vec::from([cx.pos]),
            ..Reaction::default()
        }
    } else {
        Reaction {
            ticks: Vec::from([(cx.pos, 1, TickPriority::Normal)]),
            ..Reaction::default()
        }
    }
}

pub(crate) struct Speleothem;

impl Growth for Speleothem {
    fn random(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        let kind = kind(cx);
        if kind.name == ICICLE.name && !starts(cx) && melts(cx, cx.pos) {
            return melt(cx);
        }
        let mut reaction = if kind.name == DRIPSTONE.name {
            drip::transfer(cx, dice)
        } else {
            Reaction::default()
        };
        grow::grow(cx, kind, dice, &mut reaction);
        reaction
    }
}
