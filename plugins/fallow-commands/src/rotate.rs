//! `/rotate`, with vanilla's messages.

use orewyn::cmd::Entity;
use orewyn::prelude::*;

use crate::teleport::called;

/// Where `/rotate`, and `/teleport` after a move, turn their targets.
#[derive(Debug, Clone, Copy)]
pub enum Turn<'a> {
    /// To a yaw and pitch.
    To(Rotation),
    /// Towards a point.
    Facing(Vec3),
    /// Towards an entity: its eyes when `eyes`, else its feet.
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

impl Turn<'_> {
    /// The rotation for something whose feet are at `from`.
    pub(crate) fn from(self, ctx: &Ctx, from: Vec3) -> Result<Rotation, Error> {
        Ok(match self {
            Turn::To(look) => look,
            Turn::Facing(point) => towards(from, point),
            Turn::FacingEntity(entity, eyes) => {
                let up = if eyes {
                    ctx.eye_height_any(entity.uuid)?.unwrap_or(0.0)
                } else {
                    0.0
                };
                towards(from, entity.position + Vec3::new(0.0, f64::from(up), 0.0))
            }
        })
    }
}

/// `/rotate`: turns `target` where it is.
///
/// # Errors
///
/// When a handle is gone.
pub fn rotate(ctx: &mut Ctx, target: &Entity, turn: Turn<'_>) -> Result<Text, Error> {
    let look = turn.from(ctx, target.position)?;
    match target.player {
        Some(player) => ctx.teleport(player, target.position, look)?,
        None => ctx.turn_any(target.uuid, look)?,
    }
    let name = called(ctx, target)?;
    Ok(text!("Rotated {name}"))
}
