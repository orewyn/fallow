//! A strike of a storm, which the traps take.

use fallow_mobs::Traps;
use orewyn::prelude::*;

/// Cancels a strike of a storm that the traps strike themselves.
pub(super) fn taken(
    ctx: &mut Ctx,
    traps: &mut Traps,
    bolt: &LightningStrike,
) -> Decisions<LightningStrike> {
    if bolt.cause != LightningCause::Weather {
        return Decisions::new();
    }
    let world = ctx.event_world().to_string();
    match traps.strike(ctx, &world, bolt.position) {
        Ok(true) => Decisions::new().cancel(),
        Ok(false) => Decisions::new(),
        Err(e) => {
            ctx.warn(format!("could not run a strike of the storm: {e}"));
            Decisions::new()
        }
    }
}
