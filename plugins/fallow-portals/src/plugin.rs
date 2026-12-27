//! The plugin `fallow:portals`, which this package and `plugins/fallow` compile.

use orewyn::blocks::Level;
use orewyn::prelude::*;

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
    fn framed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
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
    ) -> bool {
        let player = used.player;
        self.rules.use_frame(ctx, level, at, player, item)
    }

    #[orewyn::react("orewyn:player/use-item")]
    fn throw(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerUseItem>) {
        self.rules.use_item(ctx, r.event);
    }

    #[orewyn::located]
    fn found(&mut self, ctx: &mut Ctx, reply: &Answer<Option<BlockPos>>) {
        self.rules.located(ctx, reply);
    }

    #[orewyn::timer]
    fn fly(&mut self, ctx: &mut Ctx, name: &str) {
        self.rules.fly(ctx, name);
    }
}
