//! The plugin `fallow:statistics`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_statistics::Counter;
use orewyn::prelude::*;

// A handler has nothing to do about an error: a handle is stale only when the
// player left in the same tick, and the manifest asks for every permission.

/// The plugin of the part. One copy counts for every world of its `worlds`.
#[orewyn::plugin(id = "fallow:statistics")]
#[derive(Default)]
pub(crate) struct Statistics(Counter);

#[orewyn::handlers(id = "fallow:statistics")]
#[expect(clippy::unused_self, reason = "a handler is a method of its plugin")]
impl Statistics {
    #[orewyn::tick]
    fn time(&mut self, ctx: &mut Ctx) {
        let Some(query) = ctx.query("players") else {
            return;
        };
        // A position row is 40 bytes, with x, y and z from byte 8.
        let rows = query.column::<[u8; 40]>("host:player/position");
        let players: Vec<_> = query
            .players()
            .zip(rows.iter())
            .map(|(player, row)| {
                let at =
                    |i: usize| f64::from_le_bytes(core::array::from_fn(|b| row[8 + 8 * i + b]));
                (player, [at(0), at(1), at(2)])
            })
            .collect();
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

    #[orewyn::react("orewyn:player/death")]
    fn died(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerDeath>) {
        let _ = self.0.died(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/sleep")]
    fn slept(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerSleep>) {
        let _ = self.0.slept(ctx, r.world, r.event);
    }

    #[orewyn::react("orewyn:player/wake")]
    fn woke(&mut self, _: &mut Ctx, r: &Reaction<PlayerWake>) {
        self.0.woke(r.event.player);
    }

    #[orewyn::react("orewyn:player/break-block")]
    fn mined(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerBreakBlock>) {
        let _ = fallow_statistics::mined(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/place-block")]
    fn placed(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerPlaceBlock>) {
        let _ = fallow_statistics::placed(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/use-bucket")]
    fn bucket(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerUseBucket>) {
        let _ = fallow_statistics::bucket(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/ignite")]
    fn ignited(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerIgnite>) {
        let _ = fallow_statistics::ignited(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/consume-item")]
    fn consumed(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerConsumeItem>) {
        let _ = fallow_statistics::consumed(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/damage-item")]
    fn broke(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerDamageItem>) {
        let _ = fallow_statistics::broke(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/drop-item")]
    fn dropped(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerDropItem>) {
        let _ = fallow_statistics::dropped(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/pickup-item")]
    fn picked_up(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerPickupItem>) {
        let _ = fallow_statistics::picked_up(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/container-craft")]
    fn crafted(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerContainerCraft>) {
        let _ = fallow_statistics::crafted(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/container-open")]
    fn opened(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerContainerOpen>) {
        let _ = fallow_statistics::opened(ctx, r.world, r.event);
    }
}
