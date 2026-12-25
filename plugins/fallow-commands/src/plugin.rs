//! The plugin `fallow:commands`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.

use fallow_commands as _;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:commands")]
pub(crate) struct Commands;

#[orewyn::handlers(id = "fallow:commands")]
impl Commands {}
