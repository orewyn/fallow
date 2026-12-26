//! The plugin `fallow:loot`, which this package and `plugins/fallow` compile.
//! It holds no rules yet.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:loot")]
pub(crate) struct Loot;

#[orewyn::handlers(id = "fallow:loot")]
impl Loot {}
