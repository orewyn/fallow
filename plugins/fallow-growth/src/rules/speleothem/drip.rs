//! What drips from a dripstone stalactite: mud dries to clay, and a cauldron below fills.

use orewyn::chunks::behaviour::{Effect, Pos, Side};
use orewyn::chunks::ticks::{Reaction, TickPriority};

use super::{Cx, Dice, direction, drips_through, is_tip, starts};
use fallow_world_gen::features::flag;

/// The chances in a million that a random tick moves water or lava.
const WATER_CHANCE: u32 = 175_781;
const LAVA_CHANCE: u32 = 58_594;
/// How far vanilla looks for the root of a column, its tip and the cauldron.
const SEARCH: u32 = 11;
/// The level event of a drop that does something.
const DRIPPED: i32 = 1504;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fill {
    Water,
    Lava,
    Mud,
}

/// The block above the root of the stalactite here, which holds the drops.
fn source(cx: Cx<'_>) -> Option<Pos> {
    let mut at = cx.pos;
    for _ in 0..SEARCH {
        at = Side::Up.from(at);
        if direction(cx, cx.at(at)) != Some(Side::Down) {
            return Some(Side::Up.from(at));
        }
    }
    None
}

/// What the block at `at` feeds a stalactite.
fn feeds(cx: Cx<'_>, at: Pos) -> Option<Fill> {
    let state = cx.at(at);
    if cx.w.name(state) == "minecraft:mud" && !cx.w.view.ultrawarm() {
        return Some(Fill::Mud);
    }
    if !cx.w.flag(state, flag::FLUID_SOURCE) {
        return None;
    }
    let lava = cx.w.flag(state, flag::LAVA);
    Some(if lava { Fill::Lava } else { Fill::Water })
}

/// The tip of the stalactite that starts here.
fn tip(cx: Cx<'_>) -> Option<Pos> {
    let mut at = cx.pos;
    for _ in 0..=SEARCH {
        let state = cx.at(at);
        if is_tip(cx, state, false) {
            return Some(at);
        }
        if direction(cx, state) != Some(Side::Down) {
            return None;
        }
        at = Side::Down.from(at);
    }
    None
}

/// The first cauldron under the tip that takes `fill`, within reach of a drop.
fn cauldron(cx: Cx<'_>, tip: Pos, fill: Fill) -> Option<Pos> {
    let mut at = tip;
    for _ in 0..SEARCH {
        at = Side::Down.from(at);
        let state = cx.at(at);
        let takes = match cx.w.name(state) {
            "minecraft:cauldron" => true,
            "minecraft:water_cauldron" => fill == Fill::Water && cx.w.prop(state, "level") != "3",
            _ => false,
        };
        if takes {
            return Some(at);
        }
        if !drips_through(cx, state) {
            return None;
        }
    }
    None
}

/// May move fluid down, on a random tick of the start of a stalactite.
pub(super) fn transfer(cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
    let roll = dice.below(1_000_000);
    let nothing = Reaction::default();
    if roll >= WATER_CHANCE || direction(cx, cx.state) != Some(Side::Down) || !starts(cx) {
        return nothing;
    }
    let found = source(cx).and_then(|s| Some((s, feeds(cx, s)?)));
    let Some((from, fill)) = found else {
        return nothing;
    };
    if fill == Fill::Lava && roll >= LAVA_CHANCE {
        return nothing;
    }
    let Some(tip) = tip(cx) else {
        return nothing;
    };
    let mut reaction = Reaction::default();
    if fill == Fill::Mud {
        reaction
            .blocks
            .push((from, cx.default_of("minecraft:clay")));
    } else {
        let Some(at) = cauldron(cx, tip, fill) else {
            return nothing;
        };
        let delay = 50 + (tip[1] - at[1]).unsigned_abs();
        reaction.ticks.push((at, delay, TickPriority::Normal));
    }
    let event = Effect::Level {
        event: DRIPPED,
        data: 0,
    };
    reaction.effects.push((tip, event));
    reaction
}
