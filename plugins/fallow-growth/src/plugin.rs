//! The plugin `fallow:growth`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_growth as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:growth")]
pub(crate) struct Growth;

#[orewyn::handlers(id = "fallow:growth")]
impl Growth {}
