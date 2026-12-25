//! The plugin `fallow:archaeology`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_archaeology as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:archaeology")]
pub(crate) struct Archaeology;

#[orewyn::handlers(id = "fallow:archaeology")]
impl Archaeology {}
