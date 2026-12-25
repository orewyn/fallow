//! The plugin `fallow:hunger`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_hunger as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:hunger")]
pub(crate) struct Hunger;

#[orewyn::handlers(id = "fallow:hunger")]
impl Hunger {}
