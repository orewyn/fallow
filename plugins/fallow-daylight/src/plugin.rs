//! The plugin `fallow:daylight`, which this package and `plugins/fallow` compile.
//! It holds no rules yet.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:daylight")]
pub(crate) struct Daylight;

#[orewyn::handlers(id = "fallow:daylight")]
impl Daylight {}
