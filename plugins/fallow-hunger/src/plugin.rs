//! The plugin `fallow:hunger`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_hunger::Hunger;
use orewyn::prelude::*;

/// The plugin of the part. One copy looks after every world.
#[orewyn::plugin(id = "fallow:hunger")]
#[derive(Default)]
pub(crate) struct HungerPlugin(Hunger);

#[orewyn::handlers(id = "fallow:hunger")]
impl HungerPlugin {
    #[orewyn::tick]
    fn digest(&mut self, ctx: &mut Ctx) {
        // Fails only without a permission, and the manifest asks for each.
        let _ = self.0.tick(ctx);
    }

    #[orewyn::on_world("orewyn:world/player-entered")]
    fn entered(&mut self, _: &mut Ctx, event: &WorldEvent) {
        self.0.entered(event.player, &event.world);
    }

    #[orewyn::on_world("orewyn:world/player-left")]
    fn left(&mut self, _: &mut Ctx, event: &WorldEvent) {
        // A player that goes to another world of this instance stays.
        if event.other_world.is_empty() {
            self.0.left(event.player);
        }
    }

    #[orewyn::react("orewyn:player/exertion")]
    fn exerted(&mut self, _: &mut Ctx, r: &Reaction<PlayerExertion>) {
        self.0.exertion(r.world, r.event);
    }

    #[orewyn::react("orewyn:player/consume-item")]
    fn consumed(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerConsumeItem>) {
        self.0.consumed(r.world, r.event);
        // Fails only for a player who left in this tick.
        let _ = self.0.effects(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/teleport")]
    fn teleported(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerTeleport>) {
        // Fails only without a permission, and the manifest asks for each.
        let _ = self.0.teleported(ctx, r.event);
    }
}
