//! Block states at half the size, for the blocks of a chunk.

use super::State;

/// A block state as the blocks of a chunk hold it, at half the size:
/// [`StateRegistry::load`] refuses a report with more states than this counts.
pub type Narrow = u16;

/// What a chunk of a lazy region holds for a block that it did not read. It is no block
/// state.
pub(crate) const UNREAD: Narrow = Narrow::MAX;

/// `state` as the blocks of a chunk hold it.
#[must_use]
pub fn narrow(state: State) -> Narrow {
    Narrow::try_from(state).unwrap_or_default()
}
