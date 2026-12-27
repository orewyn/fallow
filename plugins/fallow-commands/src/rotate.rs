//! `/rotate`, with vanilla's messages.

use orewyn::cmd::Entity;
use orewyn::prelude::*;

use crate::teleport::called;

/// How high above its feet a player looks from, standing.
const EYES: f64 = 1.62;

/// Where `/rotate` turns its target.
#[derive(Debug, Clone, Copy)]
pub enum Turn<'a> {
    /// To a yaw and pitch.
    To(Rotation),
    /// Towards a point.
    Facing(Vec3),
    /// Towards an entity: its eyes when `eyes`, else its feet.
    // ponytail: only a standing player has eyes here; read the eye height once the SDK has it
    // (orewyn#2102).
    FacingEntity(&'a Entity, bool),
}

/// The `[yaw, pitch]` that looks from `from` to `to`.
#[allow(
    clippy::cast_possible_truncation,
    reason = "an angle fits the client's type"
)]
fn towards(from: Vec3, to: Vec3) -> Rotation {
    let Vec3 { x, y, z } = to - from;
    let flat = libm::sqrt(x * x + z * z);
    // Yaw 0 looks south, towards +z, and a positive pitch looks down.
    let yaw = libm::atan2(z, x).to_degrees() - 90.0;
    let yaw = if yaw < -180.0 { yaw + 360.0 } else { yaw };
    // From zero, so that level is `0` and not `-0`.
    let pitch = 0.0 - libm::atan2(y, flat).to_degrees();
    Rotation::new(yaw as f32, pitch as f32)
}

/// `/rotate`: turns `target` where it is.
///
/// # Errors
///
/// When a handle is gone.
pub fn rotate(ctx: &mut Ctx, target: &Entity, turn: Turn<'_>) -> Result<Text, Error> {
    let look = match turn {
        Turn::To(look) => look,
        Turn::Facing(point) => towards(target.position, point),
        Turn::FacingEntity(entity, eyes) => {
            let up = if eyes && entity.player.is_some() {
                EYES
            } else {
                0.0
            };
            towards(target.position, entity.position + Vec3::new(0.0, up, 0.0))
        }
    };
    match target.player {
        Some(player) => ctx.teleport(player, target.position, look)?,
        None => ctx.turn_any(&target.uuid, look)?,
    }
    let name = called(ctx, target)?;
    Ok(text!("Rotated {name}"))
}
