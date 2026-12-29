//! Bone meal on a grass block: short walks over grass, each ending in a tuft of grass or in
//! a flower of the biome.

use alloc::borrow::ToOwned as _;
use alloc::string::String;
use alloc::vec::Vec;
use orewyn::chunks::behaviour::{Pos, Side};
use orewyn::chunks::ticks::Reaction;
use serde_json::Value;

use crate::rules::tree::plot;
use crate::rules::{Cx, Dice, off};
use fallow_world_gen::features::feature::Ctx;
use fallow_world_gen::features::{PlacedFeature, flag, place_placed};
use fallow_world_gen::random::RandomSource;

/// What vanilla's feature tag `can_spawn_from_bone_meal` lists.
// ponytail: the tag is not in the data that the host gives, so a data pack that changes it
// is not followed. Upgrade path: read the tag once Orewyn extracts the tags of features.
const FLOWERS: [&str; 8] = [
    "minecraft:flower_default",
    "minecraft:flower_flower_forest",
    "minecraft:flower_swamp",
    "minecraft:flower_plain",
    "minecraft:flower_meadow",
    "minecraft:flower_cherry",
    "minecraft:wildflower",
    "minecraft:flower_pale_garden",
];

/// 128 walks, the longer ones later.
pub(super) fn meadow(cx: Cx<'_>, dice: &mut Dice<'_>) -> Reaction {
    let library = &cx.trees.0;
    let Ok(tuft) = library.placed("minecraft:grass_bonemeal") else {
        return Reaction::default();
    };
    let above = Side::Up.from(cx.pos);
    let seed = dice.0.next_u64().cast_signed();
    let blocks = plot::run(cx, library, above, &[], seed, |ctx| {
        for attempt in 0..128 {
            if let Some(pos) = walk(cx, ctx, above, attempt / 16) {
                sprout(cx, ctx, &tuft, pos);
            }
        }
        true
    });
    cx.grow_any(blocks)
}

/// Where a walk of `steps` ends; `None` when it leaves the grass or runs into a full block.
fn walk(cx: Cx<'_>, ctx: &mut Ctx, from: Pos, steps: i32) -> Option<Pos> {
    let grass = cx.default_of("minecraft:grass_block");
    let mut pos = from;
    for _ in 0..steps {
        let dx = ctx.random.next_int_bounded(3) - 1;
        let dy = (ctx.random.next_int_bounded(3) - 1) * ctx.random.next_int_bounded(3) / 2;
        pos = off(pos, dx, dy, ctx.random.next_int_bounded(3) - 1);
        let below = Side::Down.from(pos);
        let ground = ctx.region.get(below[0], below[1], below[2]);
        let here = ctx.region.get(pos[0], pos[1], pos[2]);
        if !cx.w.same_block(ground, grass) || cx.w.flag(here, flag::FULL_COLLISION) {
            return None;
        }
    }
    Some(pos)
}

/// What a walk that ends at `pos` leaves there.
fn sprout(cx: Cx<'_>, ctx: &mut Ctx, tuft: &PlacedFeature, pos: Pos) {
    let here = ctx.region.get(pos[0], pos[1], pos[2]);
    // One tuft in ten that a walk finds grows tall.
    if cx.w.name(here) == "minecraft:short_grass" && ctx.random.next_float() < 0.1 {
        let up = Side::Up.from(pos);
        if cx.w.flag(ctx.region.get(up[0], up[1], up[2]), flag::AIR) {
            let lower = cx.default_of("minecraft:tall_grass");
            ctx.region.set(pos[0], pos[1], pos[2], lower);
            let upper = cx.w.with(lower, "half", "upper");
            ctx.region.set(up[0], up[1], up[2], upper);
        }
    }
    if !cx.w.flag(here, flag::AIR) {
        return;
    }
    if ctx.random.next_float() < 0.125 {
        flower(cx, ctx, pos);
    } else {
        place_placed(ctx, tuft, pos, None);
    }
}

/// One of the flowers of the biome at `pos`, where the biome has any.
fn flower(cx: Cx<'_>, ctx: &mut Ctx, pos: Pos) {
    let id = cx.w.view.biome(pos);
    let Some(biome) = id.and_then(|id| cx.trees.1.get(id as usize)) else {
        return;
    };
    let flowers = flowers(cx, biome);
    let bound = i32::try_from(flowers.len()).unwrap_or(0);
    if bound == 0 {
        return;
    }
    let pick = usize::try_from(ctx.random.next_int_bounded(bound)).unwrap_or(0);
    let name = flowers.get(pick).map(|name| Value::from(name.as_str()));
    if let Some(Ok(found)) = name.map(|name| ctx.lib.configured_from(&name)) {
        found.place(ctx, pos);
    }
}

/// The flower features that the biome generates, in its order. A flower that it generates
/// in two ways counts twice, as in vanilla.
fn flowers(cx: Cx<'_>, biome: &str) -> Vec<String> {
    let library = &cx.trees.0;
    // A biome of a data pack has no file here and so no flowers.
    let steps = library.biome_features(biome).unwrap_or_default();
    // ponytail: only the feature that a placed feature names, not the ones inside it, which
    // no vanilla biome needs. Upgrade path: walk the selector features.
    let placed = steps.into_iter().flatten();
    placed
        .filter_map(|name| {
            let json = library.data().read("placed_feature", &name).ok()?;
            let feature = json["feature"].as_str()?;
            FLOWERS.contains(&feature).then(|| feature.to_owned())
        })
        .collect()
}
