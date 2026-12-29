//! Growth of speleothems by random ticks.

use orewyn::chunks::behaviour::{Pos, Side};
use orewyn::chunks::ticks::Reaction;

use super::{
    Cx, DRIPSTONE, Dice, ICICLE, Kind, direction, drips_through, fluid, is_tip, melts, starts,
};
use crate::rules::side_name;
use fallow_world_gen::features::State;

/// The chance in a million that a random tick grows a column: vanilla's 0.011377778.
const CHANCE: u32 = 11_378;
/// How far below a stalactite vanilla looks for the floor of a stalagmite.
const REACH: u32 = 10;

/// Whether the block at `pos` can point toward `tip`: a sturdy face or its own block behind.
fn holds(cx: Cx<'_>, name: &str, pos: Pos, tip: Side) -> bool {
    let behind = cx.at(tip.opposite().from(pos));
    cx.w.sturdy(behind, tip) || direction(cx, behind) == Some(tip) && cx.w.name(behind) == name
}

/// The state of a speleothem of `kind` at `pos`, as growth and merging set it.
fn made(cx: Cx<'_>, kind: Kind, pos: Pos, tip: Side, thickness: &str) -> State {
    let state = cx.default_of(kind.name);
    let state = cx.w.with(state, "vertical_direction", side_name(tip));
    let state = cx.w.with(state, "thickness", thickness);
    cx.set_flag(state, "waterlogged", cx.w.water_source(pos))
}

/// The tip of the column from `pos` toward `tip`, within `length` blocks.
fn find_tip(cx: Cx<'_>, name: &str, pos: Pos, tip: Side, length: u32) -> Option<Pos> {
    let mut at = pos;
    for _ in 0..length {
        let state = cx.at(at);
        if is_tip(cx, state, false) {
            return Some(at);
        }
        if direction(cx, state) != Some(tip) || cx.w.name(state) != name {
            return None;
        }
        at = tip.from(at);
    }
    is_tip(cx, cx.at(at), false).then_some(at)
}

/// Whether the state is a single tip that points to `tip`.
fn unmerged_tip(cx: Cx<'_>, state: State, tip: Side) -> bool {
    is_tip(cx, state, false) && direction(cx, state) == Some(tip)
}

fn can_tip_grow(cx: Cx<'_>, pos: Pos, tip: Side) -> bool {
    let next = cx.at(tip.from(pos));
    !fluid(cx, next)
        && (next == cx.w.data.air
            || unmerged_tip(cx, next, tip.opposite()) && cx.w.name(next) == cx.w.name(cx.at(pos)))
}

/// One block more at the end of the column at `pos` toward `tip`.
fn extend(cx: Cx<'_>, kind: Kind, pos: Pos, tip: Side, reaction: &mut Reaction) {
    let next = tip.from(pos);
    let there = cx.at(next);
    if kind.merges && unmerged_tip(cx, there, tip.opposite()) && cx.w.name(there) == kind.name {
        let (ceiling, floor) = if tip == Side::Up {
            (next, pos)
        } else {
            (pos, next)
        };
        for (at, side) in [(ceiling, Side::Down), (floor, Side::Up)] {
            reaction
                .blocks
                .push((at, made(cx, kind, at, side, "tip_merge")));
        }
    } else if there == cx.w.data.air || cx.w.water_source(next) {
        reaction
            .blocks
            .push((next, made(cx, kind, next, tip, "tip")));
        narrow(cx, pos, tip, reaction);
    }
}

/// What the column behind a new tip turns into: the old tip and the segment before it.
fn narrow(cx: Cx<'_>, pos: Pos, tip: Side, reaction: &mut Reaction) {
    let old = cx.at(pos);
    if direction(cx, old) != Some(tip) {
        return;
    }
    reaction
        .blocks
        .push((pos, cx.w.with(old, "thickness", "frustum")));
    let back = tip.opposite().from(pos);
    let before = cx.at(back);
    if direction(cx, before) == Some(tip) {
        let further = cx.at(tip.opposite().from(back));
        let thickness = if direction(cx, further) == Some(tip) {
            "middle"
        } else {
            "base"
        };
        reaction
            .blocks
            .push((back, cx.w.with(before, "thickness", thickness)));
    }
}

/// Grows the stalagmite under the stalactite tip at `pos`, if there is a floor for one.
fn stalagmite(cx: Cx<'_>, kind: Kind, pos: Pos, reaction: &mut Reaction) {
    let mut at = pos;
    for _ in 0..REACH {
        at = Side::Down.from(at);
        let state = cx.at(at);
        if fluid(cx, state) {
            return;
        }
        if unmerged_tip(cx, state, Side::Up) && can_tip_grow(cx, at, Side::Up) {
            return extend(cx, kind, at, Side::Up, reaction);
        }
        let below = Side::Down.from(at);
        if holds(cx, kind.name, at, Side::Up) && !cx.w.water_source(below) {
            return extend(cx, kind, below, Side::Up, reaction);
        }
        if kind.name == DRIPSTONE.name && !drips_through(cx, state) {
            return;
        }
    }
}

/// Whether the ceiling lets the stalactite that starts here grow.
fn fed(cx: Cx<'_>, kind: Kind) -> bool {
    let above = Side::Up.from(cx.pos);
    let ceiling = cx.w.name(cx.at(above)) == kind.grows_on;
    if kind.name == DRIPSTONE.name {
        ceiling && cx.w.water_source(Side::Up.from(above))
    } else {
        ceiling && !(kind.name == ICICLE.name && melts(cx, cx.pos))
    }
}

/// Grows the column where it can, behind vanilla's chance.
pub(super) fn grow(cx: Cx<'_>, kind: Kind, dice: &mut Dice<'_>, reaction: &mut Reaction) {
    let grows = dice.below(1_000_000) < CHANCE;
    let stalactite = direction(cx, cx.state) == Some(Side::Down);
    if !grows || !stalactite || !starts(cx) || !fed(cx, kind) {
        return;
    }
    let Some(tip) = find_tip(cx, kind.name, cx.pos, Side::Down, kind.max_length) else {
        return;
    };
    let end = cx.at(tip);
    let free = direction(cx, end) == Some(Side::Down)
        && cx.w.prop(end, "thickness") == "tip"
        && cx.w.prop(end, "waterlogged") == "false";
    if !free || !can_tip_grow(cx, tip, Side::Down) {
        return;
    }
    if kind.stalagmites && dice.one_in(2) {
        stalagmite(cx, kind, tip, reaction);
    } else {
        extend(cx, kind, tip, Side::Down, reaction);
    }
}
