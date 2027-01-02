//! The strikes of storms, which leave skeleton traps.

use orewyn::prelude::*;

use super::Traps;

/// Answers a bolt that is about to come down: the one of a trap is harmless.
pub(super) fn coming(
    ctx: &mut Ctx,
    traps: &mut Traps,
    bolt: &LightningStrike,
) -> Decisions<LightningStrike> {
    if bolt.cause != LightningCause::Weather {
        return Decisions::new();
    }
    let world = ctx.event_world().to_string();
    match traps.strike(ctx, &world, bolt.position) {
        Ok(true) => Decisions::new().set_harmless(true),
        Ok(false) => Decisions::new(),
        Err(e) => {
            ctx.warn(format!("could not run a strike of the storm: {e}"));
            Decisions::new()
        }
    }
}

/// A bolt came down. The trap horse comes with its bolt, so not with one that another
/// plugin cancelled.
pub(super) fn came(ctx: &mut Ctx, traps: &mut Traps, bolt: &LightningStrike) {
    if bolt.cause != LightningCause::Weather {
        return;
    }
    let world = ctx.event_world().to_string();
    if let Err(e) = traps.struck(ctx, &world, bolt.position) {
        ctx.warn(format!("could not leave a skeleton trap: {e}"));
    }
}
