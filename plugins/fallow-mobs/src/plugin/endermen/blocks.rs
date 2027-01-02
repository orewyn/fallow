//! The block that an enderman takes up, carries and sets down.

use fallow_mobs::{leave_at, take_at};
use orewyn::chunks::mobs::{MobAnswer, MobSense};
use orewyn::chunks::ticks::TickRandom;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;
use orewyn::rays::{Ray, RayHit};

use super::Enderman;

const HOLDABLE: &str = "minecraft:enderman_holdable";

/// The block of `carriedBlockState`: its name alone for a default state, else a compound.
pub(super) fn state_of(ctx: &mut Ctx, saved: &Tag) -> Option<BlockState> {
    let name = match saved {
        Tag::Compound(compound) => compound.get("Name").or_else(|| compound.get("id"))?,
        name => name,
    };
    let Tag::String(name) = name else {
        return None;
    };
    ctx.block_state(name).ok()
}

/// The name of a state without its properties.
pub(super) fn name_of(ctx: &mut Ctx, state: BlockState) -> Result<String, Error> {
    let full = ctx.block_state_name(state)?;
    Ok(full.split('[').next().unwrap_or(&full).into())
}

/// Whether the ground that a carried plant or cactus needs is `below`.
fn grows_on(ctx: &mut Ctx, carried: &str, below: &str) -> Result<bool, Error> {
    let short = carried.trim_start_matches("minecraft:");
    let needs = if short == "cactus" {
        "minecraft:supports_cactus"
    } else if short == "cactus_flower" || ctx.block_tagged(carried, "minecraft:small_flowers")? {
        "minecraft:supports_vegetation"
    } else if short.ends_with("_fungus") || short.ends_with("_roots") {
        "minecraft:supports_warped_fungus"
    } else {
        return Ok(true);
    };
    ctx.block_tagged(below, needs)
}

/// Whether the line from the enderman to `at` meets that block first.
fn reaches(ctx: &mut Ctx, world: WorldHandle, feet: Vec3, at: BlockPos) -> Result<bool, Error> {
    let from = Vec3::new(
        libm::floor(feet.x) + 0.5,
        f64::from(at.y) + 0.5,
        libm::floor(feet.z) + 0.5,
    );
    let to = Vec3::new(
        f64::from(at.x) + 0.5,
        f64::from(at.y) + 0.5,
        f64::from(at.z) + 0.5,
    );
    let hits = ctx.trace(world, &[Ray::new(from, to)])?;
    Ok(matches!(hits.first(), Some(Some(RayHit::Block(hit))) if hit.pos == at))
}

/// Takes up the block at `at` if the enderman may, and answers what it then carries.
fn take(
    ctx: &mut Ctx,
    world: WorldHandle,
    feet: Vec3,
    at: BlockPos,
) -> Result<Option<BlockState>, Error> {
    let Some(state) = ctx.block(world, at)? else {
        return Ok(None);
    };
    let name = name_of(ctx, state)?;
    if !ctx.block_tagged(&name, HOLDABLE)? || !reaches(ctx, world, feet, at)? {
        return Ok(None);
    }
    let air = ctx.block_state("minecraft:air")?;
    ctx.set_blocks(world, &[(at, air)], true)?;
    Ok(Some(ctx.block_state(&name)?))
}

/// Whether the carried block may be set down at `at`, on a block with a full shape.
fn fits(
    ctx: &mut Ctx,
    world: WorldHandle,
    mob: &MobSense,
    at: BlockPos,
    carried: BlockState,
) -> Result<bool, Error> {
    let below = BlockPos { y: at.y - 1, ..at };
    let (Some(here), Some(under)) = (ctx.block(world, at)?, ctx.block(world, below)?) else {
        return Ok(false);
    };
    let ground = name_of(ctx, under)?;
    let taken = mob.near.iter().map(|m| m.feet).chain([mob.feet]);
    let occupied = taken.into_iter().any(|f| orewyn::mobs::block_of(f) == at);
    let carried = name_of(ctx, carried)?;
    Ok(name_of(ctx, here)? == "minecraft:air"
        && ground != "minecraft:bedrock"
        && ctx.has_collision(world, under)?
        && !occupied
        && grows_on(ctx, &carried, &ground)?)
}

/// One tick of its two block goals, while the game rule `mob_griefing` holds.
pub(super) fn carry(
    ctx: &mut Ctx,
    world: WorldHandle,
    mob: &MobSense,
    one: &mut Enderman,
    answer: &mut MobAnswer,
    random: &mut TickRandom,
) -> Result<(), Error> {
    let Some(carried) = one.carried else {
        return Ok(());
    };
    let next = match carried {
        None => match take_at(mob.feet, random) {
            Some(at) if ctx.game_rule(world, "mob_griefing")? == "true" => {
                take(ctx, world, mob.feet, at)?
            }
            _ => None,
        },
        Some(state) => match leave_at(mob.feet, random) {
            Some(at)
                if ctx.game_rule(world, "mob_griefing")? == "true"
                    && fits(ctx, world, mob, at, state)? =>
            {
                ctx.set_blocks(world, &[(at, state)], true)?;
                None
            }
            _ => Some(state),
        },
    };
    if next != carried {
        one.carried = Some(next);
        let shown = next.map_or(0, |s| s.0);
        let looks = core::mem::take(&mut answer.action.looks);
        answer.action.looks = looks.number("carried_block", i32::try_from(shown).unwrap_or(0));
    }
    Ok(())
}
