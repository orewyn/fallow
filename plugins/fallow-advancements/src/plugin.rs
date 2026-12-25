//! The plugin `fallow:advancements`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_advancements as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:advancements")]
pub(crate) struct Advancements;

#[orewyn::handlers(id = "fallow:advancements")]
impl Advancements {}
