//! Coral blocks, plants and fans die out of water, and plants and fans need a floor or a wall.

use alloc::{format, vec};

use orewyn::chunks::behaviour::{Pos, Side};
use orewyn::chunks::ticks::Reaction;

use super::{Cx, Dice, Growth, HORIZONTAL, SIDES, later, side_name};
use fallow_world_gen::features::State;
use fallow_world_gen::running::World;

pub(crate) struct Coral;

/// Whether the coral at `pos` has water in it or beside it.
fn wet(cx: Cx<'_>, pos: Pos) -> bool {
    let water = |s| cx.w.holds_fluid(s, "water");
    let soaked = |s| water(s) || cx.w.prop(s, "waterlogged") == "true";
    cx.w.prop(cx.state, "waterlogged") == "true"
        || SIDES
            .into_iter()
            .any(|side: Side| soaked(cx.at(side.from(pos))))
}

/// The dead block of a living coral.
fn dead(cx: Cx<'_>) -> Option<State> {
    let name = cx.w.name(cx.state).strip_prefix("minecraft:")?;
    if name.starts_with("dead_") {
        return None;
    }
    let dead =
        cx.w.data
            .registry
            .default_state(&format!("minecraft:dead_{name}"))?;
    let dead = cx.w.with(dead, "waterlogged", "false");
    Some(cx.w.with(dead, "facing", cx.w.prop(cx.state, "facing")))
}

/// The delay before dry coral dies, and how much may be added.
const DIES: u32 = 60;
const LATER: u32 = 40;

/// Whether the floor or the wall that a plant or a fan needs is there. A coral block needs none.
fn held(cx: Cx<'_>) -> bool {
    if cx.w.is(cx.state, "CoralBlock") {
        return true;
    }
    let (on, face) = if cx.w.is(cx.state, "BaseCoralWallFanBlock") {
        let facing = cx.w.prop(cx.state, "facing");
        let side = HORIZONTAL.into_iter().find(|s| side_name(*s) == facing);
        side.map_or((Side::Down, Side::Up), |s| (s.opposite(), s))
    } else {
        (Side::Down, Side::Up)
    };
    let place = on.from(cx.pos);
    // A support in a chunk that is not loaded is not gone.
    let there = cx.w.view.state(place);
    there.is_none_or(|support| cx.w.sturdy(support, face))
}

impl Growth for Coral {
    fn ticks(&self, _: &World<'_>, _: State) -> bool {
        false
    }

    fn wants_tick(&self, cx: Cx<'_>) -> Option<u32> {
        if dead(cx).is_none() || wet(cx, cx.pos) {
            return None;
        }
        // The position stands in for vanilla's roll, so that the tick is the same each time.
        let [x, y, z] = cx.pos;
        let spread = x.wrapping_add(y).wrapping_add(z).unsigned_abs() % LATER;
        Some(DIES + spread)
    }

    fn shaped(&self, cx: Cx<'_>) -> Reaction {
        if held(cx) {
            later(cx, self.wants_tick(cx))
        } else {
            Reaction {
                breaks: vec![cx.pos],
                ..Reaction::default()
            }
        }
    }

    fn scheduled(&self, cx: Cx<'_>, _: &mut Dice<'_>) -> Reaction {
        match dead(cx) {
            Some(state) if !wet(cx, cx.pos) => cx.fade(state),
            _ => Reaction::default(),
        }
    }
}
