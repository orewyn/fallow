//! The plugin `fallow:statistics`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_nearby::positions;
use fallow_statistics::Counter;
use orewyn::prelude::*;

// A handler has nothing to do about an error: a handle is stale only when the
// player left in the same tick, and the manifest asks for every permission.

/// The plugin of the part. One copy counts for every world.
#[orewyn::plugin(id = "fallow:statistics")]
#[derive(Default)]
pub(crate) struct Statistics(Counter);

#[orewyn::handlers(id = "fallow:statistics")]
#[expect(clippy::unused_self, reason = "a handler is a method of its plugin")]
impl Statistics {
    #[orewyn::tick]
    fn time(&mut self, ctx: &mut Ctx) {
        let players = positions(ctx);
        let _ = self.0.tick(ctx, &players);
    }

    #[orewyn::react("orewyn:player/move")]
    fn moved(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerMove>) {
        let _ = self.0.moved(ctx, r.world, r.event);
    }

    #[orewyn::react("orewyn:player/teleport")]
    fn teleported(&mut self, _: &mut Ctx, r: &Reaction<PlayerTeleport>) {
        self.0.displaced(r.event.player);
    }

    #[orewyn::react("orewyn:player/respawn")]
    fn respawned(&mut self, _: &mut Ctx, r: &Reaction<PlayerRespawn>) {
        self.0.displaced(r.event.player);
    }

    #[orewyn::on_world("orewyn:world/player-entered")]
    fn entered(&mut self, _: &mut Ctx, event: &WorldEvent) {
        // A join has no world before it.
        if !event.other_world.is_empty() {
            self.0.displaced(event.player);
        }
    }

    #[orewyn::on_world("orewyn:world/player-left")]
    fn left(&mut self, _: &mut Ctx, event: &WorldEvent) {
        // A player that goes to another world of this instance stays.
        if event.other_world.is_empty() {
            self.0.left(event.player);
        }
    }

    #[orewyn::react("orewyn:player/died")]
    fn died(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerDied>) {
        let _ = self.0.died(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/wake")]
    fn woke(&mut self, _: &mut Ctx, r: &Reaction<PlayerWake>) {
        self.0.displaced(r.event.player);
    }

    #[orewyn::react("orewyn:player/mined")]
    fn mined(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerMined>) {
        let _ = fallow_statistics::mined(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/used")]
    fn used(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerUsed>) {
        let _ = fallow_statistics::used(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/crafted")]
    fn crafted(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerCrafted>) {
        let _ = fallow_statistics::crafted(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/dropped")]
    fn dropped(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerDropped>) {
        let _ = fallow_statistics::dropped(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/picked-up")]
    fn picked_up(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerPickedUp>) {
        let _ = fallow_statistics::picked_up(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/broke")]
    fn broke(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerBroke>) {
        let _ = fallow_statistics::broke(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/interacted")]
    fn interacted(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerInteracted>) {
        let _ = fallow_statistics::interacted(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/fell")]
    fn fell(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerFell>) {
        let _ = fallow_statistics::fell(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/hurt")]
    fn hurt(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerHurt>) {
        let _ = fallow_statistics::hurt(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/hit")]
    fn hit(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerHit>) {
        let _ = fallow_statistics::hit(ctx, r.event);
    }

    #[orewyn::react("orewyn:world/entity-death")]
    fn killed(&mut self, ctx: &mut Ctx, r: &Reaction<EntityDeath>) {
        let _ = fallow_statistics::killed(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/quit")]
    fn quit(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerQuit>) {
        let _ = fallow_statistics::quit(ctx, r.event);
    }
}
