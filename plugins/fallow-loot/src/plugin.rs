//! The plugin `fallow:loot`, which this package and `plugins/fallow` compile.
//! The rules are in the rest of this package.

use fallow_loot::fill_chest;
use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:loot")]
pub(crate) struct Loot;

#[orewyn::handlers(id = "fallow:loot")]
impl Loot {
    /// A chest of a structure gets its loot when a player opens it, and no
    /// other plugin cancels that.
    #[orewyn::react("orewyn:player/container-open")]
    #[allow(clippy::unused_self, reason = "the SDK calls a handler on the plugin")]
    fn opened(&mut self, ctx: &mut Ctx, r: &Reaction<'_, PlayerContainerOpen>) {
        let world = ctx.world(r.world);
        if let Err(why) = world.and_then(|w| fill_chest(ctx, w, r.event.block)) {
            ctx.warn(why.message());
        }
    }
}
