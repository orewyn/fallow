//! The plugin `fallow:sculk`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_sculk as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:sculk")]
pub(crate) struct Sculk;

#[orewyn::handlers(id = "fallow:sculk")]
impl Sculk {}
