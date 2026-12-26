//! The plugin `fallow:statistics`, which this package and `plugins/fallow` compile.
//! It holds no rules yet.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:statistics")]
pub(crate) struct Statistics;

#[orewyn::handlers(id = "fallow:statistics")]
impl Statistics {}
