//! The plugin `fallow:fishing`, which this package and `plugins/fallow` compile.
//! The rules are in the modules beside it.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:fishing")]
pub(crate) struct Fishing;

#[orewyn::handlers(id = "fallow:fishing")]
impl Fishing {}
