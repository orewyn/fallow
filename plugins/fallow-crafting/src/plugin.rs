//! The plugin `fallow:crafting`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_crafting as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:crafting")]
pub(crate) struct Crafting;

#[orewyn::handlers(id = "fallow:crafting")]
impl Crafting {}
