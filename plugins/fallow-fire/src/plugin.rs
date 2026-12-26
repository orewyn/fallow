//! The plugin `fallow:fire`, which this package and `plugins/fallow` compile.
//! It holds no rules yet.

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:fire")]
pub(crate) struct Fire;

#[orewyn::handlers(id = "fallow:fire")]
impl Fire {}
