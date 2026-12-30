//! Bone meal on a plant. A use that vanilla accepts
//! costs the bone meal even when its roll fails.

mod crops;
mod decor;
mod ground;
mod growing;
mod hanging;
mod lichen;
mod meadow;

use alloc::string::String;
use orewyn::chunks::behaviour::Pos;
use orewyn::chunks::ticks::Reaction;

use super::tree::plot;
use super::{Cx, Dice, tree};
use crops::{crops, pitcher, stems};
use decor::decor;
use fallow_world_gen::features::pos::Pos as FeaturePos;
use ground::ground;
use growing::{growing, shoot, stalk};
use hanging::hanging;
use lichen::lichen;

/// What bone meal does to the block; `None` where it does nothing and is kept.
pub(crate) fn bonemeal(cx: Cx<'_>, dice: &mut Dice<'_>) -> Option<Reaction> {
    let is = |class| cx.w.is(cx.state, class);
    if is("PitcherCropBlock") {
        pitcher(cx)
    } else if is("CropBlock") {
        crops(cx, dice)
    } else if is("StemBlock") {
        stems(cx, dice)
    } else if is("CocoaBlock") {
        older(cx, "age", 2)
    } else if is("SweetBerryBushBlock") {
        older(cx, "age", 3)
    } else if is("MangrovePropaguleBlock") && cx.w.prop(cx.state, "hanging") == "true" {
        older(cx, "age", 4)
    } else if is("SaplingBlock") {
        Some(rolled(dice, 0.45, |dice| tree::advance(cx, dice)))
    } else if is("GrowingPlantBlock") {
        growing(cx, dice)
    } else if is("BambooSaplingBlock") {
        shoot(cx)
    } else if is("BambooStalkBlock") {
        stalk(cx, dice)
    } else if let Some((feature, chance)) = lone(cx) {
        Some(rolled(dice, chance, |dice| {
            featured(cx, dice, &feature, cx.pos, &[cx.pos])
        }))
    } else if is("GlowLichenBlock") {
        lichen(cx, dice)
    } else {
        ground(cx, dice)
            .or_else(|| decor(cx, dice))
            .or_else(|| hanging(cx, dice))
    }
}

/// The feature that an azalea or a mushroom grows, and the chance that bone meal grows it.
fn lone(cx: Cx<'_>) -> Option<(String, f32)> {
    let is = |class| cx.w.is(cx.state, class);
    if is("AzaleaBlock") {
        Some(("azalea_tree".into(), 0.45))
    } else if is("MushroomBlock") {
        let name = cx.w.name(cx.state).trim_start_matches("minecraft:");
        Some((format!("huge_{name}"), 0.4))
    } else {
        None
    }
}

/// The tree or huge mushroom of the plant at once, with no roll and no light; `None` where
/// none grows from the block.
pub(crate) fn tree_now(cx: Cx<'_>, dice: &mut Dice<'_>) -> Option<Reaction> {
    if let Some((feature, _)) = lone(cx) {
        return Some(featured(cx, dice, &feature, cx.pos, &[cx.pos]));
    }
    let hanging =
        cx.w.is(cx.state, "MangrovePropaguleBlock") && cx.w.prop(cx.state, "hanging") == "true";
    (cx.w.is(cx.state, "SaplingBlock") && !hanging).then(|| tree::grow(cx, dice))
}

fn rolled(
    dice: &mut Dice<'_>,
    chance: f32,
    then: impl FnOnce(&mut Dice<'_>) -> Reaction,
) -> Reaction {
    if dice.chance(chance) {
        then(dice)
    } else {
        Reaction::default()
    }
}

fn older(cx: Cx<'_>, key: &str, max: u32) -> Option<Reaction> {
    let age = cx.number(cx.state, key);
    (age < max).then(|| cx.grow(vec![(cx.pos, cx.set_number(cx.state, key, age + 1))]))
}

/// Two to five stages.
fn stages(dice: &mut Dice<'_>) -> u32 {
    2 + dice.below(4)
}

fn featured(
    cx: Cx<'_>,
    dice: &mut Dice<'_>,
    name: &str,
    origin: FeaturePos,
    cleared: &[Pos],
) -> Reaction {
    let seed = dice.0.next_u64().cast_signed();
    cx.grow_any(plot::feature(cx, &cx.trees.0, name, origin, cleared, seed))
}
