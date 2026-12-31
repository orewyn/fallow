//! The plugin `fallow:totem`, which this package and `plugins/fallow` compile.

use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:totem")]
#[derive(Default)]
pub(crate) struct Totem {
    rules: fallow_totem::Totems,
}

#[orewyn::handlers(id = "fallow:totem")]
impl Totem {
    #[orewyn::on("orewyn:player/death")]
    fn player(&mut self, _: &mut Ctx, event: &PlayerDeath) -> Decisions<PlayerDeath> {
        self.rules.player(event)
    }

    #[orewyn::on("orewyn:world/entity-death")]
    fn mob(&mut self, _: &mut Ctx, event: &EntityDeath) -> Decisions<EntityDeath> {
        self.rules.mob(event)
    }

    #[orewyn::tick]
    fn finish(&mut self, ctx: &mut Ctx) {
        self.rules.tick(ctx);
    }
}
