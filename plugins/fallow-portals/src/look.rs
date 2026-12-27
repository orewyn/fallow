//! What a player looks at.

use orewyn::prelude::*;
use orewyn::rays::{Ray, RayHit};

/// Whether the player at `eyes` looks at a frame of an end portal, where vanilla throws none.
pub(crate) fn looks_at_frame(
    ctx: &mut Ctx,
    world: WorldHandle,
    eyes: Vec3,
    look: Rotation,
    reach: f64,
) -> bool {
    let (yaw, pitch) = (
        f64::from(look.yaw).to_radians(),
        f64::from(look.pitch).to_radians(),
    );
    let way = Vec3::new(
        -libm::sin(yaw) * libm::cos(pitch) * reach,
        -libm::sin(pitch) * reach,
        libm::cos(yaw) * libm::cos(pitch) * reach,
    );
    // A world without physics traces no ray: the eye is thrown there.
    let Ok(hits) = ctx.trace(world, &[Ray::new(eyes.into(), (eyes + way).into())]) else {
        return false;
    };
    let Some(Some(RayHit::Block(hit))) = hits.into_iter().next() else {
        return false;
    };
    let state = ctx.block(world, hit.pos);
    let Ok(Some(state)) = state else {
        return false;
    };
    ctx.block_state_name(state)
        .is_ok_and(|n| n.starts_with("minecraft:end_portal_frame"))
}
