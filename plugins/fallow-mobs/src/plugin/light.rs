//! What the light and the difficulty of a world are, which no mind sees.

use super::minds::found_world;
use super::{Ctx, Error, Handle, Vec, format};
use super::{any_gives, lit};
use orewyn::chunks::Vec3;
use orewyn::chunks::mobs::MobBatch;
use orewyn::mobs::block_of;
use orewyn::prelude::Difficulty;

/// Whether each place of `places` is lit now. None is where the instance does not say.
pub(super) fn bright(ctx: &mut Ctx, world: Handle, places: &[Vec3]) -> Vec<bool> {
    read(ctx, world, places).unwrap_or_else(|e| {
        ctx.warn(format!("could not read the light of the mobs: {e}"));
        Vec::new()
    })
}

fn read(ctx: &mut Ctx, world: Handle, places: &[Vec3]) -> Result<Vec<bool>, Error> {
    let world = found_world(ctx, world)?;
    let (time, weather) = (ctx.world_time(world)?, ctx.weather(world)?);
    let blocks: Vec<_> = places.iter().map(|&at| block_of(at)).collect();
    let light = ctx.light(world, &blocks)?;
    Ok(light
        .iter()
        .map(|l| l.is_some_and(|l| lit(l.sky, l.block, time, weather)))
        .collect())
}

/// The difficulty of the world when a mob of `batch` can bite with an effect that depends on it,
/// else or when the instance does not say, peaceful.
pub(super) fn difficulty_for_bites(ctx: &mut Ctx, world: Handle, batch: &MobBatch) -> Difficulty {
    if !any_gives(batch) {
        return Difficulty::Peaceful;
    }
    let asked = found_world(ctx, world).and_then(|world| ctx.difficulty(world));
    asked.unwrap_or_else(|e| {
        ctx.warn(format!("could not read the difficulty: {e}"));
        Difficulty::Peaceful
    })
}
