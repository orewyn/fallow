//! Pumpkin and melon stems, attached or not, and the fruit beside them.

use orewyn::chunks::behaviour::Side;
use orewyn::chunks::ticks::Reaction;

use super::{Cx, Dice, Growth, HORIZONTAL, crop, set, side_name};

pub(crate) struct Stem;

impl Growth for Stem {
    fn random(&self, cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
        if cx.brightness(cx.pos) < 9 || !crop::grows(cx, dice) {
            return Reaction::default();
        }
        let age = cx.number(cx.state, "age");
        if age < 7 {
            return cx.grow(vec![(cx.pos, cx.set_number(cx.state, "age", age + 1))]);
        }
        fruit(cx, dice)
    }
}

/// A grown stem puts its fruit on one side and turns toward it.
fn fruit(cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
    let Some(side) = dice.pick(&HORIZONTAL) else {
        return Reaction::default();
    };
    // `minecraft:pumpkin_stem` grows `minecraft:pumpkin` and turns into
    // `minecraft:attached_pumpkin_stem`.
    let kind = cx.w.name(cx.state).trim_start_matches("minecraft:");
    let kind = kind.trim_end_matches("_stem");
    let place = side.from(cx.pos);
    let ground = cx.at(Side::Down.from(place));
    let supports = format!("supports_{kind}_stem_fruit");
    if !cx.empty(place) || !cx.w.tagged(ground, &supports) {
        return Reaction::default();
    }
    let attached = cx.default_of(&format!("minecraft:attached_{kind}_stem"));
    cx.grow(vec![
        (place, cx.default_of(&format!("minecraft:{kind}"))),
        (cx.pos, cx.w.with(attached, "facing", side_name(side))),
    ])
}

/// A stem that is turned toward its fruit.
pub(crate) struct Attached;

impl Growth for Attached {
    fn shaped(&self, cx: Cx<'_>) -> Reaction {
        let kind = cx.w.name(cx.state).trim_start_matches("minecraft:");
        let kind = kind
            .trim_start_matches("attached_")
            .trim_end_matches("_stem");
        let ground = cx.at(Side::Down.from(cx.pos));
        if !cx.w.tagged(ground, &format!("supports_{kind}_stem")) {
            return Reaction {
                breaks: vec![cx.pos],
                ..Reaction::default()
            };
        }
        let facing = cx.w.prop(cx.state, "facing");
        let Some(side) = HORIZONTAL.into_iter().find(|s| side_name(*s) == facing) else {
            return Reaction::default();
        };
        let fruit = cx.default_of(&format!("minecraft:{kind}"));
        // A fruit in a chunk that is not loaded is not gone.
        match cx.w.view.state(side.from(cx.pos)) {
            Some(beside) if !cx.w.same_block(beside, fruit) => {
                let stem = cx.default_of(&format!("minecraft:{kind}_stem"));
                set(vec![(cx.pos, cx.set_number(stem, "age", 7))])
            }
            _ => Reaction::default(),
        }
    }
}
