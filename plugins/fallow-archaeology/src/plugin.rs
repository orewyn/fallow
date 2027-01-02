//! The plugin `fallow:archaeology`, which this package and `plugins/fallow` compile.

use orewyn::blocks::{BlockUse, HeldUse, Level};
use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:archaeology")]
#[derive(Default)]
pub(crate) struct Brushes {
    rules: fallow_archaeology::Archaeology,
}

#[orewyn::handlers(id = "fallow:archaeology")]
impl Brushes {
    #[orewyn::hold_use]
    fn hold(
        &mut self,
        _ctx: &mut Ctx,
        _level: &mut Level<'_>,
        _at: BlockPos,
        _used: BlockUse,
        item: &str,
    ) -> u32 {
        self.rules.hold(item)
    }

    #[orewyn::held_use]
    fn brushes(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        held: HeldUse,
        _item: &str,
    ) -> u32 {
        self.rules.held_use(ctx, level, at, held)
    }

    #[orewyn::tick]
    fn settle(&mut self, ctx: &mut Ctx) {
        self.rules.tick(ctx);
    }
}
