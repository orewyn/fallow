//! What the engine knows of a state without a host.

use super::Redstone;
use crate::redstone::BlockId;
use crate::redstone::state::Kind;

impl Redstone {
    /// The block of a state, which is what a scheduled tick and an update name.
    #[must_use]
    pub fn block_of(&self, state: u32) -> BlockId {
        self.table.info(state).block
    }

    /// Whether this engine gives the block of the state a behaviour.
    #[must_use]
    pub fn handles(&self, state: u32) -> bool {
        !matches!(
            self.table.info(state).kind,
            Kind::Other | Kind::Air | Kind::Slime | Kind::Honey
        )
    }

    /// What the engine does with the block of a state.
    pub(crate) fn kind(&self, state: u32) -> Kind {
        self.table.info(state).kind
    }
}
