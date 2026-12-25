//! The plugin `fallow:portals`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_portals as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:portals")]
pub(crate) struct Portals;

#[orewyn::handlers(id = "fallow:portals")]
impl Portals {}
