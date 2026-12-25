//! The plugin `fallow:fishing`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_fishing as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:fishing")]
pub(crate) struct Fishing;

#[orewyn::handlers(id = "fallow:fishing")]
impl Fishing {}
