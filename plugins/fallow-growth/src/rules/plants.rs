//! Kelp and the vines that grow in a line: only the head grows.

use orewyn::chunks::behaviour::{Pos, Side};
use orewyn::chunks::ticks::Reaction;

use super::{Cx, Dice, Growth, destroyed, later, set};
use fallow_world_gen::features::State;
use fallow_world_gen::running::World;

/// Whether the head can grow into a place: water for kelp, air for the vines.
pub(super) fn takes(cx: Cx<'_>, place: Pos) -> bool {
    if cx.w.name(cx.state) == "minecraft:kelp" {
        let there = cx.w.view.state(place);
        there.is_some_and(|s| cx.w.name(s) == "minecraft:water")
    } else {
        cx.empty(place)
    }
}

/// The head and the body block of each growing plant, and the side that it grows to.
pub(super) const PLANTS: [(&str, &str, Side); 4] = [
    ("minecraft:kelp", "minecraft:kelp_plant", Side::Up),
    (
        "minecraft:cave_vines",
        "minecraft:cave_vines_plant",
        Side::Down,
    ),
    (
        "minecraft:twisting_vines",
        "minecraft:twisting_vines_plant",
        Side::Up,
    ),
    (
        "minecraft:weeping_vines",
        "minecraft:weeping_vines_plant",
        Side::Down,
    ),
];

/// Whether the part still holds on to the part that it grew from, or to a sturdy face.
fn held(cx: Cx<'_>) -> bool {
    let name = cx.w.name(cx.state);
    let Some(&(_, _, side)) = PLANTS.iter().find(|p| name == p.0 || name == p.1) else {
        return true;
    };
    // Kelp needs its water too.
    let kelp = name.starts_with("minecraft:kelp");
    if kelp && !cx.w.water_source(cx.pos) && !cx.w.is(cx.state, "KelpPlantBlock") {
        return false;
    }
    // A holder in a chunk that is not loaded is not gone.
    let holder = cx.w.view.state(side.opposite().from(cx.pos));
    holder.is_none_or(|h| cx.w.is(h, "GrowingPlantBlock") || cx.w.sturdy(h, side))
}

/// A tick later when the part no longer holds on.
fn unheld(cx: Cx<'_>) -> Option<u32> {
    (!held(cx)).then_some(1)
}

/// What the tick of [`unheld`] does: the part breaks, unless it holds on again.
fn breaks_unheld(cx: Cx<'_>) -> Reaction {
    if held(cx) {
        Reaction::default()
    } else {
        destroyed(cx)
    }
}

/// A head with its plant beyond it becomes body; a body that lost what was beyond it becomes
/// the head, with an age from its place in place of vanilla's random one.
fn turned(cx: Cx<'_>) -> Option<State> {
    let name = cx.w.name(cx.state);
    let &(head, body, side) = PLANTS.iter().find(|p| name == p.0 || name == p.1)?;
    // A neighbour in a chunk that is not loaded is not gone.
    let beyond = cx.w.view.state(side.from(cx.pos))?;
    let other = cx.w.name(beyond);
    let more = other == head || other == body;
    let block = match (name == head, more) {
        (true, true) => body,
        (false, false) => head,
        _ => return None,
    };
    let mut next = cx.default_of(block);
    let berries = cx.w.prop(cx.state, "berries");
    if !berries.is_empty() {
        next = cx.w.with(next, "berries", berries);
    }
    if !more {
        let [x, y, z] = cx.pos;
        let age = x.wrapping_add(y).wrapping_add(z).unsigned_abs() % 25;
        next = cx.set_number(next, "age", age);
    }
    Some(next)
}

/// A change beside a part of a plant: it becomes head or body, and breaks a tick later
/// without its support.
fn reshaped(cx: Cx<'_>, wants_tick: Option<u32>) -> Reaction {
    let mut out = later(cx, wants_tick);
    if let Some(next) = turned(cx) {
        out.blocks = set(vec![(cx.pos, next)]).blocks;
    }
    out
}

pub(crate) struct Head;

/// The rest of the plant only breaks when what held it is gone.
pub(crate) struct Body;

impl Growth for Body {
    fn ticks(&self, _: &World<'_>, _: State) -> bool {
        false
    }

    fn shaped(&self, cx: Cx<'_>) -> Reaction {
        reshaped(cx, self.wants_tick(cx))
    }

    fn wants_tick(&self, cx: Cx<'_>) -> Option<u32> {
        unheld(cx)
    }

    fn scheduled(&self, cx: Cx<'_>, _: &mut Dice<'_>) -> Reaction {
        breaks_unheld(cx)
    }
}

impl Growth for Head {
    fn ticks(&self, w: &World<'_>, state: State) -> bool {
        w.prop(state, "age") != "25"
    }

    fn random(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        let name = cx.w.name(cx.state);
        let Some(&(_, _, side)) = PLANTS.iter().find(|p| p.0 == name) else {
            return Reaction::default();
        };
        let chance = if name == "minecraft:kelp" { 0.14 } else { 0.1 };
        let age = cx.number(cx.state, "age");
        if age >= 25 || !dice.chance(chance) {
            return Reaction::default();
        }
        let place = side.from(cx.pos);
        if !takes(cx, place) {
            return Reaction::default();
        }
        let mut head = cx.set_number(cx.state, "age", age + 1);
        if name == "minecraft:cave_vines" {
            head = cx.set_flag(head, "berries", dice.chance(0.11));
        }
        cx.grow(vec![(place, head)])
    }

    fn shaped(&self, cx: Cx<'_>) -> Reaction {
        reshaped(cx, self.wants_tick(cx))
    }

    fn wants_tick(&self, cx: Cx<'_>) -> Option<u32> {
        unheld(cx)
    }

    fn scheduled(&self, cx: Cx<'_>, _: &mut Dice<'_>) -> Reaction {
        breaks_unheld(cx)
    }
}
