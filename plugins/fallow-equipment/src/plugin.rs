//! The plugin `fallow:equipment`, which this package and `plugins/fallow` compile.

use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:equipment")]
#[derive(Default)]
pub(crate) struct Equipment;

#[orewyn::handlers(id = "fallow:equipment")]
impl Equipment {
    #[orewyn::tick]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn worn(&mut self, ctx: &mut Ctx) {
        // Fails only without a permission, and the manifest asks for each.
        let _ = fallow_equipment::turtle_helmets(ctx);
    }
}
