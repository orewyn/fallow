//! The systems of the mobs, which run in the tick. The manifest lets the tick sleep while
//! nobody is online.

use orewyn::prelude::*;

use super::{EVERY, Mobs, PHANTOM_EVERY, TRAP_EVERY};

impl Mobs {
    pub(super) fn systems(&mut self, ctx: &mut Ctx) {
        let (before, now) = (core::mem::replace(&mut self.ran, ctx.tick()), ctx.tick());
        let due = |every: u32| now / u64::from(every) != before / u64::from(every);
        let done = self.hives.tick(ctx);
        report(ctx, "hives", done);
        let done = self.foxes.tick(ctx);
        report(ctx, "foxes", done);
        let done = self.gear.tick(ctx);
        report(ctx, "shearing", done);
        let done = self.puffs.play(ctx);
        report(ctx, "pufferfish", done);
        if due(TRAP_EVERY) {
            let done = self.traps.tick(ctx);
            report(ctx, "traps", done);
        }
        if due(PHANTOM_EVERY) {
            let done = self.phantoms.tick(ctx);
            report(ctx, "phantoms", done);
        }
        if due(EVERY) {
            let done = self.strays.try_one(ctx);
            report(ctx, "strays", done);
        }
    }
}

/// Warns of the system `name` that failed.
fn report(ctx: &mut Ctx, name: &str, done: Result<(), Error>) {
    if let Err(e) = done {
        ctx.warn(format!("could not run the {name}: {e}"));
    }
}
