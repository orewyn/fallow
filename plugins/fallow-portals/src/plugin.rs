//! The plugin `fallow:portals`, which this package and `plugins/fallow` compile.
//! It holds no rules yet.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:portals")]
pub(crate) struct Portals;

#[orewyn::handlers(id = "fallow:portals")]
impl Portals {}
