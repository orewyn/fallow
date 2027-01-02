//! The block entities as command blocks left them in this tick. A read of the instance shows
//! the start of the tick, so a chain would not see what the block behind it just gave.

use alloc::collections::BTreeMap;

use orewyn::nbt::Compound;
use orewyn::prelude::*;

use super::Site;

/// The most blocks that are kept before those of earlier ticks go.
const KEPT: usize = 4096;

#[derive(Debug, Default)]
pub(super) struct Kept(BTreeMap<(WorldHandle, i32, i32, i32), (u64, Compound)>);

impl Kept {
    /// The block entity at `at`, with what was written in this tick.
    pub(super) fn data(&self, site: &mut dyn Site, at: BlockPos) -> Compound {
        let world = site.world();
        let now = site.ctx().game_time(world).ok();
        match self.0.get(&(world, at.x, at.y, at.z)) {
            Some((time, data)) if Some(*time) == now => data.clone(),
            _ => site.read(at),
        }
    }

    pub(super) fn write(
        &mut self,
        site: &mut dyn Site,
        at: BlockPos,
        data: Compound,
    ) -> Result<(), Error> {
        let world = site.world();
        let now = site.ctx().game_time(world)?;
        site.store(at, &data)?;
        if self.0.len() >= KEPT {
            self.0.retain(|_, (time, _)| *time == now);
        }
        self.0.insert((world, at.x, at.y, at.z), (now, data));
        Ok(())
    }
}
