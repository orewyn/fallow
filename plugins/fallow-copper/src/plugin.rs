//! The plugin `fallow:copper`, which this package and `plugins/fallow` compile.
//! It holds no rules yet.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:copper")]
pub(crate) struct Copper;

#[orewyn::handlers(id = "fallow:copper")]
impl Copper {}
