//! The plugin `fallow:world-gen`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_world_gen as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:world-gen")]
pub(crate) struct WorldGen;

#[orewyn::handlers(id = "fallow:world-gen")]
impl WorldGen {}
