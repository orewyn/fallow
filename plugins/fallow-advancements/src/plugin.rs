//! The plugin `fallow:advancements`, which this package and `plugins/fallow` compile.
//! It holds no rules yet.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:advancements")]
pub(crate) struct Advancements;

#[orewyn::handlers(id = "fallow:advancements")]
impl Advancements {}
