//! The plugin `fallow:maps`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_maps as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:maps")]
pub(crate) struct Maps;

#[orewyn::handlers(id = "fallow:maps")]
impl Maps {}
