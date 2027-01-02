//! What drips from a dripstone stalactite: mud dries to clay, and a cauldron below fills.

use orewyn::chunks::behaviour::{Effect, Pos, Side};
use orewyn::chunks::ticks::{Reaction, TickPriority};

use super::{Cx, Dice, Growth, direction, drips_through, is_tip, starts};
use crate::rules::set;
use fallow_world_gen::features::{State, flag};
use fallow_world_gen::running::World;

/// The chances in a million that a random tick moves water or lava.
const WATER_CHANCE: u32 = 175_781;
const LAVA_CHANCE: u32 = 58_594;
/// How far vanilla looks for the root of a column, its tip and the cauldron.
const SEARCH: u32 = 11;
/// The level event of a drop that does something.
const DRIPPED: i32 = 1504;
/// The level events of a cauldron that a drop of water or lava reached.
const FILLED_WATER: i32 = 1047;
const FILLED_LAVA: i32 = 1046;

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

/// What is dripping onto the cauldron here, from a stalactite above it.
fn dripping(cx: Cx<'_>) -> Option<Fill> {
    let mut at = cx.pos;
    for _ in 0..SEARCH {
        at = Side::Up.from(at);
        let state = cx.at(at);
        if direction(cx, state) == Some(Side::Down)
            && cx.w.prop(state, "thickness") == "tip"
            && cx.w.prop(state, "waterlogged") == "false"
        {
            let stalactite = Cx {
                pos: at,
                state,
                ..cx
            };
            return source(stalactite).and_then(|from| feeds(cx, from));
        }
        if !drips_through(cx, state) {
            return None;
        }
    }
    None
}

/// A cauldron, which a drop reaches by the scheduled tick that the stalactite asked for.
pub(crate) struct Cauldron;

impl Growth for Cauldron {
    fn ticks(&self, _: &World<'_>, _: State) -> bool {
        false
    }

    fn wants_tick(&self, _: Cx<'_>) -> Option<u32> {
        None
    }

    fn scheduled(&self, cx: Cx<'_>, _: &mut Dice<'_>) -> Reaction {
        let (block, level) = match (cx.w.name(cx.state), dripping(cx)) {
            ("minecraft:cauldron", Some(Fill::Water | Fill::Mud)) => {
                ("minecraft:water_cauldron", Some(1))
            }
            ("minecraft:cauldron", Some(Fill::Lava)) => ("minecraft:lava_cauldron", None),
            ("minecraft:water_cauldron", Some(Fill::Water | Fill::Mud)) => {
                let level = cx.number(cx.state, "level");
                if level >= 3 {
                    return Reaction::default();
                }
                ("minecraft:water_cauldron", Some(level + 1))
            }
            _ => return Reaction::default(),
        };
        let mut next = cx.default_of(block);
        if let Some(level) = level {
            next = cx.set_number(next, "level", level);
        }
        let event = Effect::Level {
            event: if block == "minecraft:lava_cauldron" {
                FILLED_LAVA
            } else {
                FILLED_WATER
            },
            data: 0,
        };
        let mut out = set(vec![(cx.pos, next)]);
        out.effects.push((cx.pos, event));
        out
    }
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
