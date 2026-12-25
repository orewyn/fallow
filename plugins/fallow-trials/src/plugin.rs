//! The plugin `fallow:trials`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_trials as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:trials")]
pub(crate) struct Trials;

#[orewyn::handlers(id = "fallow:trials")]
impl Trials {}
