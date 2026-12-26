//! The plugin `fallow:redstone`, which this package and `plugins/fallow` compile.
//! It holds no rules yet.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:redstone")]
pub(crate) struct Redstone;

#[orewyn::handlers(id = "fallow:redstone")]
impl Redstone {}
