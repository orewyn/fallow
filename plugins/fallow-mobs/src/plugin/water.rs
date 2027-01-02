//! The mobs that water hurts: they take damage in water and in rain.

use alloc::format;

use orewyn::Uuid;
use orewyn::chunks::mobs::{MobBatch, MobSense};
use orewyn::prelude::*;

/// The types that water hurts.
const HURT: [&str; 1] = ["blaze"];
/// Below this temperature it snows where it rains.
const FREEZES: f32 = 0.15;

/// Whether `mob` stands in water or in rain.
pub(super) fn wet(ctx: &mut Ctx, world: WorldHandle, mob: &MobSense) -> Result<bool, Error> {
    let at = orewyn::mobs::block_of(mob.feet);
    let Some(state) = ctx.block(world, at)? else {
        return Ok(false);
    };
    if ctx.block_state_name(state)?.starts_with("minecraft:water") {
        return Ok(true);
    }
    let Some(biome) = ctx.biomes(world, &[at])?.into_iter().next().flatten() else {
        return Ok(false);
    };
    let climate = ctx.biome_climate(biome)?;
    Ok(ctx.weather(world)? != Weather::Clear
        && climate.precipitation
        && climate.temperature >= FREEZES
        && ctx
            .height(world, HeightKind::MotionBlocking, at)?
            .is_some_and(|top| top <= at.y))
}

/// Hurts each mob of the batch that water hurts by 1 while it is wet.
pub(super) fn hurt_mobs(ctx: &mut Ctx, world: WorldHandle, batch: &MobBatch) {
    for mob in batch.mobs.iter().filter(|m| HURT.contains(&&*m.kind)) {
        let done = wet(ctx, world, mob).and_then(|wet| {
            if wet {
                ctx.damage_any(Uuid(mob.id), "minecraft:drown", 1.0)?;
            }
            Ok(())
        });
        if let Err(e) = done {
            ctx.warn(format!("could not hurt a mob in water: {e}"));
        }
    }
}
