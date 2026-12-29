//! Bone meal on the blocks that spread plants around themselves.

use orewyn::chunks::behaviour::Side;
use orewyn::chunks::ticks::Reaction;

use super::featured;
use super::meadow::meadow;
use crate::rules::{Cx, Dice, off};

/// The blocks that spread plants around themselves.
pub(super) fn ground(cx: Cx<'_>, dice: &mut Dice<'_>) -> Option<Reaction> {
    let above = Side::Up.from(cx.pos);
    let name = cx.w.name(cx.state);
    if !cx.empty(above) {
        return None;
    }
    match name {
        "minecraft:grass_block" => Some(meadow(cx, dice)),
        "minecraft:netherrack" => nylium(cx, dice),
        "minecraft:short_grass" | "minecraft:fern" => Some(tall(cx)),
        "minecraft:moss_block" => Some(featured(cx, dice, "moss_patch_bonemeal", above, &[])),
        "minecraft:pale_moss_block" => {
            Some(featured(cx, dice, "pale_moss_patch_bonemeal", above, &[]))
        }
        "minecraft:crimson_nylium" | "minecraft:warped_nylium" => {
            Some(featured(cx, dice, "nylium_bonemeal", above, &[]))
        }
        _ => None,
    }
}

/// Short grass and ferns grow to two blocks.
fn tall(cx: Cx<'_>) -> Reaction {
    let block = if cx.w.name(cx.state) == "minecraft:fern" {
        "minecraft:large_fern"
    } else {
        "minecraft:tall_grass"
    };
    let lower = cx.default_of(block);
    cx.grow(vec![
        (cx.pos, lower),
        (Side::Up.from(cx.pos), cx.w.with(lower, "half", "upper")),
    ])
}

/// Netherrack beside nylium turns into it.
fn nylium(cx: Cx<'_>, dice: &mut Dice<'_>) -> Option<Reaction> {
    let near = |block: &str| {
        (-1..=1).any(|dx| {
            (-1..=1).any(|dy| (-1..=1).any(|dz| cx.w.name(cx.at(off(cx.pos, dx, dy, dz))) == block))
        })
    };
    let (crimson, warped) = ("minecraft:crimson_nylium", "minecraft:warped_nylium");
    let block = match (near(crimson), near(warped)) {
        (true, true) => *dice.pick(&[&crimson, &warped])?,
        (true, false) => crimson,
        (false, true) => warped,
        (false, false) => return None,
    };
    Some(cx.grow(vec![(cx.pos, cx.default_of(block))]))
}
