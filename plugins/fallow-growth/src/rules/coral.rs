//! Coral blocks, plants and fans die out of water. Orewyn schedules the tick in which they do.

use alloc::format;

use orewyn::chunks::behaviour::{Pos, Side};
use orewyn::chunks::ticks::Reaction;

use super::{Cx, Dice, Growth, SIDES};
use fallow_world_gen::features::{State, flag};
use fallow_world_gen::running::World;

pub(crate) struct Coral;

/// Whether the coral at `pos` has water in it or beside it.
fn wet(cx: Cx<'_>, pos: Pos) -> bool {
    let water = |s| cx.w.flag(s, flag::FLUID_SOURCE | flag::FLUID) && !cx.w.flag(s, flag::LAVA);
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

impl Growth for Coral {
    fn ticks(&self, _: &World<'_>, _: State) -> bool {
        false
    }

    fn scheduled(&self, cx: Cx<'_>, _: &mut Dice<'_>) -> Reaction {
        match dead(cx) {
            Some(state) if !wet(cx, cx.pos) => cx.fade(state),
            _ => Reaction::default(),
        }
    }
}
