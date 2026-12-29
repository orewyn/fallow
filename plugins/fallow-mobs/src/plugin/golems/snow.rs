//! A snow golem in its biome: it melts in heat, rain and water, and leaves snow in the cold.

use orewyn::chunks::mobs::MobSense;
use orewyn::prelude::*;

use super::uuid;

/// Above this biome temperature a snow golem melts, and below the other it leaves snow.
const MELTS: f32 = 1.0;
const SNOWS: f32 = 0.8;
/// Below this temperature it snows where it rains.
const FREEZES: f32 = 0.15;
fn block_of(at: [f64; 3]) -> BlockPos {
    let [x, y, z] = orewyn::mobs::block_of(at);
    BlockPos { x, y, z }
}

/// Melts a snow golem in heat, rain and water, and lays snow under it in the cold.
pub(super) fn tick(ctx: &mut Ctx, world: WorldHandle, mob: &MobSense) -> Result<(), Error> {
    let at = block_of(mob.feet);
    let Some(biome) = ctx.biomes(world, &[at])?.into_iter().next().flatten() else {
        return Ok(());
    };
    let climate = ctx.biome_climate(biome)?;
    let Some(state) = ctx.block(world, at)? else {
        return Ok(());
    };
    if climate.temperature > MELTS {
        return ctx.damage_any(&uuid(mob.id), "minecraft:on_fire", 1.0);
    }
    let rains = ctx.weather(world)? != Weather::Clear
        && climate.precipitation
        && climate.temperature >= FREEZES
        && ctx
            .height(world, HeightKind::MotionBlocking, at)?
            .is_some_and(|top| top <= at.y);
    if rains || ctx.block_state_name(state)?.starts_with("minecraft:water") {
        return ctx.damage_any(&uuid(mob.id), "minecraft:drown", 1.0);
    }
    if climate.temperature >= SNOWS || ctx.game_rule(world, "mob_griefing")? != "true" {
        return Ok(());
    }
    let below = BlockPos { y: at.y - 1, ..at };
    let Some(ground) = ctx.block(world, below)? else {
        return Ok(());
    };
    // `ponytail:` any block but air, water, lava and ice holds snow, a slab too. Upgrade
    // path: the shapes of blocks.
    let name = ctx.block_state_name(ground)?;
    let holds = !["air", "water", "lava", "ice", "snow["]
        .iter()
        .any(|no| name.trim_start_matches("minecraft:").contains(no));
    if state == ctx.block_state("minecraft:air")? && mob.on_ground && holds {
        ctx.set_blocks(world, &[(at, ctx.block_state("minecraft:snow")?)], true)?;
    }
    Ok(())
}
