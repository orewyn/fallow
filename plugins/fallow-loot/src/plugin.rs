//! The plugin `fallow:loot`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_loot as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:loot")]
pub(crate) struct Loot;

#[orewyn::handlers(id = "fallow:loot")]
impl Loot {}
