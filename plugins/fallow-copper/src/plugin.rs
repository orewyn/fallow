//! The plugin `fallow:copper`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_copper as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:copper")]
pub(crate) struct Copper;

#[orewyn::handlers(id = "fallow:copper")]
impl Copper {}
