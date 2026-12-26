//! The plugin `fallow:hunger`, which this package and `plugins/fallow` compile.
//! It holds no rules yet.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:hunger")]
pub(crate) struct Hunger;

#[orewyn::handlers(id = "fallow:hunger")]
impl Hunger {}
