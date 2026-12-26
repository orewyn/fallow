//! What the player who fishes sees and hears of the fish.

use fallow_fishing::{block_of, toward};
use orewyn::prelude::*;

use super::Cast;

/// The place `distance` blocks from the bobber towards `angle` degrees, on the water, or
/// `None` where there is no water under it.
fn on_the_water(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: [f64; 3],
    angle: f32,
    distance: f64,
) -> Result<Option<[f64; 3]>, Error> {
    let spot = toward(at, angle, distance);
    let [x, y, z] = block_of(spot);
    let Some(state) = ctx.block(world, [x, y - 1, z])? else {
        return Ok(None);
    };
    let water = ctx.block_state_name(state)?.starts_with("minecraft:water[");
    Ok(water.then_some(spot))
}

/// A splash of a fish that is not coming yet.
pub(super) fn splash(
    ctx: &mut Ctx,
    cast: &mut Cast,
    world: WorldHandle,
    at: [f64; 3],
    angle: f32,
    distance: f64,
) -> Result<(), Error> {
    let Some(spot) = on_the_water(ctx, world, at, angle, distance)? else {
        return Ok(());
    };
    let count = 2 + u32::try_from(cast.random.below(2)).unwrap_or(0);
    ctx.particle(cast.player, "splash", spot, [0.1, 0.0, 0.1], count)
}

/// The wake of a fish that swims up to the bobber.
pub(super) fn wake(
    ctx: &mut Ctx,
    cast: &mut Cast,
    world: WorldHandle,
    at: [f64; 3],
    angle: f32,
    distance: f64,
) -> Result<(), Error> {
    let Some(spot) = on_the_water(ctx, world, at, angle, distance)? else {
        return Ok(());
    };
    if cast.random.below(20) < 3 {
        ctx.particle(cast.player, "bubble", spot, [0.1; 3], 1)?;
    }
    ctx.particle(cast.player, "fishing", spot, [0.1, 0.0, 0.1], 2)
}

/// The splash of a bite.
pub(super) fn bite(ctx: &mut Ctx, cast: &mut Cast, at: [f64; 3]) -> Result<(), Error> {
    let [a, b] = [(); 2].map(|()| u16::try_from(cast.random.below(1000)).unwrap_or(0));
    let pitch = 1.0 + (f32::from(a) - f32::from(b)) * 0.0004;
    let sound = Sound::new("entity.fishing_bobber.splash")
        .category(SoundCategory::Neutral)
        .volume(0.25)
        .pitch(pitch);
    ctx.play_sound(cast.player, &sound, at)?;
    let surface = [at[0], at[1] + 0.5, at[2]];
    for kind in ["bubble", "fishing"] {
        ctx.particle(cast.player, kind, surface, [0.25, 0.0, 0.25], 6)?;
    }
    Ok(())
}
