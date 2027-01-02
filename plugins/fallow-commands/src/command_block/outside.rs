//! Command blocks as a handler outside a block hook reaches them.

use alloc::vec;

use orewyn::blocks::ScheduledTick;
use orewyn::nbt::{self, Compound};
use orewyn::prelude::*;

use super::{CommandBlockState, Site};

/// A [`Site`] over the context.
pub struct Outside<'a> {
    ctx: &'a mut Ctx,
    world: WorldHandle,
}

impl<'a> Outside<'a> {
    /// The blocks of `world`.
    pub fn new(ctx: &'a mut Ctx, world: WorldHandle) -> Self {
        Self { ctx, world }
    }
}

impl Site for Outside<'_> {
    fn ctx(&mut self) -> &mut Ctx {
        self.ctx
    }

    fn world(&self) -> WorldHandle {
        self.world
    }

    fn state(&mut self, at: BlockPos) -> Option<CommandBlockState> {
        let state = self.ctx.blocks(self.world, &[at]).ok()?;
        let name = self.ctx.block_state_name(state.into_iter().next()??).ok()?;
        CommandBlockState::parse(&name)
    }

    fn read(&mut self, at: BlockPos) -> Compound {
        let chunk = ChunkPos {
            x: at.x >> 4,
            z: at.z >> 4,
        };
        let all = self.ctx.block_entities(self.world, &[chunk]);
        let found = all
            .ok()
            .and_then(|all| all.into_iter().find(|e| e.at == at));
        found
            .and_then(|e| nbt::read_unnamed(&e.nbt).ok())
            .unwrap_or_default()
    }

    fn schedule(&mut self, at: BlockPos) -> Result<(), Error> {
        let tick = ScheduledTick {
            at,
            delay: 1,
            priority: 0,
            fluid: false,
        };
        self.ctx.schedule_ticks(self.world, vec![tick])
    }
}
