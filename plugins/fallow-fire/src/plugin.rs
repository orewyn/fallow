//! The plugin `fallow:fire`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_fire as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:fire")]
pub(crate) struct Fire;

#[orewyn::handlers(id = "fallow:fire")]
impl Fire {}
