//! The plugin `fallow:commands`, which this package and `plugins/fallow` compile.
//! It holds no rules yet.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:commands")]
pub(crate) struct Commands;

#[orewyn::handlers(id = "fallow:commands")]
impl Commands {}
