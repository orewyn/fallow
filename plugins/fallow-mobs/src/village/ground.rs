//! The blocks and paths that a townsfolk asks the instance for.
//!
//! `ponytail:` the same as the private one of the SDK's `Minds`, which cannot lend a mind to
//! its caller between ticks. Upgrade path: an SDK call that hands it out.

use orewyn::chunks::BlockPos;
use orewyn::chunks::db::{decode, encode};
use orewyn::chunks::mobs::MobWorld;
use orewyn::chunks::paths::{FoundPath, PathQuery};
use orewyn::world::host::mobs::ground;
use orewyn::world::host::types::handles::WorldHandle as Handle;

pub(super) struct Ground(pub(super) Handle);

impl Ground {
    fn is(&self, BlockPos { x, y, z }: BlockPos, bit: u8) -> bool {
        ground::block(self.0, x, y, z).is_ok_and(|b| b & (1 << bit) != 0)
    }
}

impl MobWorld for Ground {
    fn find_path(&mut self, query: &PathQuery) -> Option<FoundPath> {
        decode(&ground::find_path(self.0, &encode(query)).ok()?)
    }

    fn solid(&self, block: BlockPos) -> bool {
        self.is(block, 0)
    }

    fn water(&self, block: BlockPos) -> bool {
        self.is(block, 1)
    }

    fn wooden_door(&self, block: BlockPos) -> bool {
        self.is(block, 2)
    }

    fn grazeable(&self, block: BlockPos) -> bool {
        self.is(block, 3)
    }
}
