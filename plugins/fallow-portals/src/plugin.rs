//! The plugin `fallow:portals`, which this package and `plugins/fallow` compile.

use orewyn::blocks::ItemCost;
use orewyn::blocks::Level;
use orewyn::blocks::Side;
use orewyn::prelude::*;

/// The timer that runs every tick while the exit of a gateway is looked for.
const GATEWAYS: &str = "gateways";
/// The timer that runs every tick while a player travels.
const TRAVELS: &str = "travels";

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:portals")]
#[derive(Default)]
pub(crate) struct Portals {
    rules: fallow_portals::Portals,
}

#[orewyn::handlers(id = "fallow:portals")]
impl Portals {
    #[orewyn::placed]
    fn lit(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, _old: BlockState) {
        self.rules.fire_placed(ctx, level, at);
    }

    #[orewyn::shape_changed]
    fn framed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, _side: Side) {
        self.rules.shape_changed(ctx, level, at);
    }

    #[orewyn::use_block]
    fn eye(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        used: orewyn::blocks::BlockUse,
        item: &str,
    ) -> Option<ItemCost> {
        let player = used.player;
        let taken = self.rules.use_frame(ctx, level, at, player, item);
        taken.then_some(ItemCost::Keep)
    }

    #[orewyn::react("orewyn:player/use-item")]
    fn throw(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerUseItem>) {
        self.rules.use_item(ctx, r.event);
    }

    #[orewyn::located]
    fn found(&mut self, ctx: &mut Ctx, reply: &Answer<Option<BlockPos>>) {
        self.rules.located(ctx, reply);
    }

    #[orewyn::react("orewyn:player/portal")]
    fn travel(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerPortal>) {
        let event = r.event;
        // The world that the plugins settled on.
        let to = match r.values("to") {
            [Value::Str(to)] => to,
            _ => &event.to,
        };
        if to.is_empty() {
            return;
        }
        let began = self
            .rules
            .travel(ctx, event.player, event.portal, event.block, to)
            .and_then(|began| if began { ctx.every(TRAVELS, 1) } else { Ok(()) });
        if let Err(e) = began {
            ctx.warn(format!("could not travel through a portal: {e}"));
        }
    }

    #[orewyn::points_found]
    fn partners(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<BlockPos>>) {
        self.rules.points_found(ctx, reply);
    }

    #[orewyn::react("orewyn:world/gateway")]
    fn gateway(&mut self, ctx: &mut Ctx, r: &Reaction<GatewayEntry>) {
        let began = self
            .rules
            .gateway_entered(ctx, r.world, r.event.gateway)
            .and_then(|began| {
                if began {
                    ctx.every(GATEWAYS, 1)
                } else {
                    Ok(())
                }
            });
        if let Err(e) = began {
            ctx.warn(format!(
                "could not look for the exit of an end gateway: {e}"
            ));
        }
    }

    #[orewyn::timer]
    fn timed(&mut self, ctx: &mut Ctx, name: &str) {
        self.rules.fly(ctx, name);
        if name == TRAVELS
            && !self.rules.seek_travels(ctx)
            && let Err(e) = ctx.cancel(TRAVELS)
        {
            ctx.warn(format!("could not stop the timer: {e}"));
        }
        if name == GATEWAYS
            && !self.rules.seek_exits(ctx)
            && let Err(e) = ctx.cancel(GATEWAYS)
        {
            ctx.warn(format!("could not stop the timer: {e}"));
        }
    }
}
