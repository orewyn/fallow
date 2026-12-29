//! The plugin `fallow:advancements`, which this package and `plugins/fallow` compile.

use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:advancements")]
#[derive(Default)]
pub(crate) struct Advancements;

#[orewyn::handlers(id = "fallow:advancements")]
impl Advancements {
    #[orewyn::react("orewyn:advancement/load")]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn load(&mut self, ctx: &mut Ctx, _: &Reaction<'_, AdvancementLoad>) {
        match fallow_advancements::add_vanilla(ctx, |_| true) {
            Ok(added) => ctx.info(alloc::format!("added {added} vanilla advancements")),
            Err(why) => ctx.warn(alloc::format!(
                "vanilla's advancements are not added. Set \"vanilla:advancements\" = false \
                 in [plugins]: {why}"
            )),
        }
    }
}
