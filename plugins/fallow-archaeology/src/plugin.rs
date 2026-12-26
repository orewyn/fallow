//! The plugin `fallow:archaeology`, which this package and `plugins/fallow` compile.
//! It holds no rules yet.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:archaeology")]
pub(crate) struct Archaeology;

#[orewyn::handlers(id = "fallow:archaeology")]
impl Archaeology {}
