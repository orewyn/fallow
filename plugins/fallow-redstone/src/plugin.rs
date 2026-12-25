//! The plugin `fallow:redstone`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_redstone as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:redstone")]
pub(crate) struct Redstone;

#[orewyn::handlers(id = "fallow:redstone")]
impl Redstone {}
