//! The plugin `fallow:mobs`, which this package and `plugins/fallow` compile.
//! It holds no rules yet.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:mobs")]
pub(crate) struct Mobs;

#[orewyn::handlers(id = "fallow:mobs")]
impl Mobs {}
