//! The plugin `fallow:daylight`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_daylight as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:daylight")]
pub(crate) struct Daylight;

#[orewyn::handlers(id = "fallow:daylight")]
impl Daylight {}
