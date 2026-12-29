//! The plugin `fallow:loot`, which this package and `plugins/fallow` compile.

use orewyn::blocks::{ContainerFill, Level};
use orewyn::loot::ContainerLoot;
use orewyn::prelude::*;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:loot")]
pub(crate) struct Loot;

#[orewyn::handlers(id = "fallow:loot")]
impl Loot {
    /// A container gets the loot of its own table and seed, with the luck of
    /// who opened it, as vanilla fills it. The instance rolls it, spreads it
    /// over the slots and gives the advancement trigger.
    #[orewyn::fill_loot]
    #[allow(
        clippy::unused_self,
        clippy::unnecessary_wraps,
        reason = "the SDK gives the signature of the handler"
    )]
    fn fill(
        &mut self,
        _: &mut Ctx,
        _: &mut Level<'_>,
        _: BlockPos,
        fill: &ContainerFill,
    ) -> Option<ContainerLoot> {
        Some(fill.asked.clone())
    }
}
