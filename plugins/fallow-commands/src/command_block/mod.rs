//! Vanilla's command blocks: when they run, the chain behind them, and what they keep.
//!
//! [`CommandBlocks`] does the rules over a [`Site`], which is how the caller reaches the
//! blocks: a block hook reads them through its level, and a handler outside one through the
//! context.

mod block;
mod chain;
mod kept;
mod outside;
mod run;
mod screen;

pub use block::{CommandBlockFace, CommandBlockState};
pub use outside::Outside;
pub use run::CommandBlocks;

use orewyn::blocks::BlockEntity;
use orewyn::nbt::{self, Compound};
use orewyn::prelude::*;

/// How command blocks are reached.
pub trait Site {
    /// The context of the call.
    fn ctx(&mut self) -> &mut Ctx;
    /// The world of the blocks.
    fn world(&self) -> WorldHandle;
    /// The command block at `at`, or `None` for any other block and where none is loaded.
    fn state(&mut self, at: BlockPos) -> Option<CommandBlockState>;
    /// The block entity at `at` as the tick began, empty where there is none.
    fn read(&mut self, at: BlockPos) -> Compound;
    /// Writes the block entity at `at`, at the end of the tick.
    ///
    /// # Errors
    ///
    /// When the instance refuses the write.
    fn store(&mut self, at: BlockPos, data: &Compound) -> Result<(), Error> {
        let entity = BlockEntity {
            at,
            nbt: nbt::write_unnamed(data),
        };
        let world = self.world();
        self.ctx().set_block_entities(world, &[entity])
    }
    /// Schedules a tick of the block at `at` for the next tick.
    ///
    /// # Errors
    ///
    /// When the instance refuses the tick.
    fn schedule(&mut self, at: BlockPos) -> Result<(), Error>;
}
