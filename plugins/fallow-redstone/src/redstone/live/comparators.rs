//! Telling comparators that what they read changed.

use orewyn::chunks::BlockPos;
use orewyn::chunks::behaviour::BlockLevel;

use super::RedstoneLive;
use crate::redstone::{BlockId, Direction, Kind, offset};

impl RedstoneLive {
    /// Tells the comparators that read `pos`.
    pub(super) fn tell_comparators(
        &self,
        level: &mut dyn BlockLevel,
        pos: BlockPos,
        source: BlockId,
    ) {
        for dir in Direction::HORIZONTAL {
            let mut near = offset(pos, dir);
            let state = level.state(near.into()).unwrap_or(self.engine.air);
            if self.shape(state).conductor {
                near = offset(near, dir);
            }
            let at = near.into();
            if level
                .state(at)
                .is_some_and(|s| self.engine.kind(s) == Kind::Comparator)
            {
                level.notify(at, source.0);
            }
        }
    }
}
