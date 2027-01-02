//! The dried ghast: in water it soaks up, step by step, and hatches a happy ghast; out of water
//! it dries again.

use alloc::string::ToString as _;
use alloc::vec::Vec;

use orewyn::chunks::ticks::{Reaction, TickPriority};
use orewyn::nbt_data::{Compound, Tag};

use super::{Cx, Dice, Growth, Young, set};

/// The ticks between two steps.
const STEP: u32 = 5000;
/// The level at which the next step hatches.
const SOAKED: u32 = 3;

pub(crate) struct DriedGhast;

fn wet(cx: Cx<'_>) -> bool {
    cx.w.prop(cx.state, "waterlogged") == "true"
}

fn hydrated(cx: Cx<'_>, level: u32) -> Reaction {
    set(Vec::from([(
        cx.pos,
        cx.set_number(cx.state, "hydration", level),
    )]))
}

/// The yaw of what faces the side of that name.
fn yaw_of(facing: &str) -> f32 {
    match facing {
        "west" => 90.0,
        "north" => 180.0,
        "east" => 270.0,
        _ => 0.0,
    }
}

/// The block turns to water, and a baby happy ghast is in it.
fn hatch(cx: Cx<'_>) -> Reaction {
    let [x, y, z] = cx.pos;
    cx.nest.young.borrow_mut().push(Young {
        kind: "happy_ghast",
        at: [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5],
        yaw: yaw_of(cx.w.prop(cx.state, "facing")),
        data: Compound::from([("Age".to_string(), Tag::Int(-24_000))]),
    });
    let mut heard = cx.nest.heard.borrow_mut();
    heard.push((cx.pos, "entity.ghastling.spawn"));
    set(Vec::from([(cx.pos, cx.default_of("minecraft:water"))]))
}

impl Growth for DriedGhast {
    fn random(&self, cx: Cx<'_>, _: &mut Dice<'_>) -> Reaction {
        if !wet(cx) && cx.number(cx.state, "hydration") == 0 {
            return Reaction::default();
        }
        // A tick that already waits is not added twice.
        Reaction {
            ticks: Vec::from([(cx.pos, STEP, TickPriority::Normal)]),
            ..Reaction::default()
        }
    }

    fn scheduled(&self, cx: Cx<'_>, _: &mut Dice<'_>) -> Reaction {
        let level = cx.number(cx.state, "hydration");
        if !wet(cx) {
            let drier = level.checked_sub(1);
            return drier.map_or_else(Reaction::default, |level| hydrated(cx, level));
        }
        if level >= SOAKED {
            return hatch(cx);
        }
        let mut heard = cx.nest.heard.borrow_mut();
        heard.push((cx.pos, "block.dried_ghast.transition"));
        hydrated(cx, level + 1)
    }
}
