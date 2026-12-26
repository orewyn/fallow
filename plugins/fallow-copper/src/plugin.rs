//! The plugin `fallow:copper`, which this package and `plugins/fallow` compile.

use orewyn::blocks::Level;
use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:copper")]
#[derive(Default)]
pub(crate) struct Copper {
    rules: fallow_copper::Copper,
}

#[orewyn::handlers(id = "fallow:copper")]
impl Copper {
    #[orewyn::random_tick]
    fn age(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.rules.random_tick(ctx, level, at);
    }
}
