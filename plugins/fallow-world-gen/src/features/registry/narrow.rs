//! Block states at half the size, for the blocks of a chunk.

use super::State;

/// A block state as the blocks of a chunk hold it, at half the size:
/// [`StateRegistry::load`] refuses a report with more states than this counts.
pub type Narrow = u16;

/// `state` as the blocks of a chunk hold it.
#[must_use]
pub fn narrow(state: State) -> Narrow {
    Narrow::try_from(state).unwrap_or_default()
}
