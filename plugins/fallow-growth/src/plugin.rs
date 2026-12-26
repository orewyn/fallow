//! The plugin `fallow:growth`, which this package and `plugins/fallow` compile.
//! It holds no rules yet.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:growth")]
pub(crate) struct Growth;

#[orewyn::handlers(id = "fallow:growth")]
impl Growth {}
