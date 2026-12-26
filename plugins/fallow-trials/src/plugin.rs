//! The plugin `fallow:trials`, which this package and `plugins/fallow` compile.
//! It holds no rules yet.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:trials")]
pub(crate) struct Trials;

#[orewyn::handlers(id = "fallow:trials")]
impl Trials {}
