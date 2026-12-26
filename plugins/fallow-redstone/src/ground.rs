//! The level of the plugin as the engine's [`BlockLevel`]. Updates run in the plugin, depth
//! first; what the engine cannot read over the public SDK answers as if it were not there.

use alloc::format;
use core::cell::RefCell;

use orewyn::blocks::Level;
use orewyn::chunks::BlockRegistry;
use orewyn::chunks::behaviour::{BlockLevel, BlockView, Flags, LiveBlocks, Pos, Side};
use orewyn::prelude::*;

mod level;

use crate::claims::claimed;
use crate::rules::{Engine, Memory};

/// How deep updates nest before the rest waits in a queue, so the stack of the plugin holds.
const DEPTH: u32 = 64;

/// One hook's view of the world.
pub(crate) struct Ground<'a, 'l> {
    ctx: &'a mut Ctx,
    level: RefCell<&'a mut Level<'l>>,
    engine: &'a Engine,
    memory: &'a mut Memory,
    time: u64,
    depth: u32,
    later: Vec<(Pos, u32)>,
}

const fn place([x, y, z]: Pos) -> BlockPos {
    BlockPos::new(x, y, z)
}

impl<'a, 'l> Ground<'a, 'l> {
    pub(crate) fn new(
        ctx: &'a mut Ctx,
        level: &'a mut Level<'l>,
        engine: &'a Engine,
        memory: &'a mut Memory,
    ) -> Self {
        let time = ctx.world_time(level.world()).unwrap_or(0);
        Self {
            ctx,
            level: RefCell::new(level),
            engine,
            memory,
            time,
            depth: 0,
            later: Vec::new(),
        }
    }

    /// The claimed block at `pos` that has this state.
    fn mine(&self, pos: Pos) -> Option<u32> {
        let state = self.state(pos)?;
        self.engine
            .blocks
            .block_name(state)
            .is_some_and(claimed)
            .then_some(state)
    }

    fn report(&mut self, done: Result<(), Error>) {
        if let Err(e) = done {
            self.ctx
                .warn(format!("a circuit could not change the world: {e}"));
        }
    }

    /// Runs the updates that waited.
    pub(crate) fn drain(&mut self) {
        // A bound, so that a circuit that never rests cannot hold the call.
        for _ in 0..4096 {
            let Some((pos, block)) = self.later.pop() else {
                return;
            };
            self.notify(pos, block);
        }
        self.later.clear();
    }

    /// Asks the block at `pos` for its shape after its neighbours on `sides` changed.
    pub(crate) fn reshape(&mut self, pos: Pos, sides: &[Side]) {
        let Some(state) = self.mine(pos) else {
            return;
        };
        let engine = self.engine;
        let air = engine.blocks.state_id("minecraft:air", &[]).unwrap_or(0);
        let mut next = state;
        for &side in sides {
            if observer(&engine.blocks, state) && !self.saw(pos, state, side) {
                continue;
            }
            next = engine.live.update_shape(self, pos, next, side);
            if next == air {
                self.destroy(pos);
                return;
            }
        }
        if next != state {
            self.set(pos, next, Flags::SHAPES);
        }
    }

    /// Whether `side` is the face of the observer and the block there changed since it looked.
    /// The host names no side of a shape update, so the observer must remember.
    fn saw(&mut self, pos: Pos, state: u32, side: Side) -> bool {
        if facing(&self.engine.blocks, state) != Some(name(side)) {
            return false;
        }
        let front = self.state(side.from(pos)).unwrap_or(0);
        self.memory.seen.insert(pos, front) != Some(front)
    }

    /// The hooks of a block that was set in place of `old`.
    pub(crate) fn placed(&mut self, engine: &Engine, pos: Pos, old: u32) {
        let Some(state) = self.mine(pos) else {
            return;
        };
        let blocks = &engine.blocks;
        let new = blocks.block_name(old) != blocks.block_name(state);
        if new {
            let connected = engine.live.placement_state(self, pos, state);
            if connected != state {
                self.set(pos, connected, Flags::ALL);
            }
            if observer(blocks, state) {
                let front = Side::SHAPE_ORDER
                    .iter()
                    .find(|&&s| facing(blocks, state) == Some(name(s)));
                if let Some(&front) = front {
                    let seen = self.state(front.from(pos)).unwrap_or(0);
                    self.memory.seen.insert(pos, seen);
                }
            }
        }
        engine.live.placed(self, pos, old);
        if new {
            engine.live.placed_by(self, pos);
            engine.live.neighbour_changed(self, pos, u32::MAX);
        }
    }

    pub(crate) fn touch(&mut self, pos: Pos) {
        self.memory.touched.insert(pos, self.time);
    }
}

fn observer(blocks: &BlockRegistry, state: u32) -> bool {
    blocks.block_name(state) == Some("minecraft:observer")
}

fn facing(blocks: &BlockRegistry, state: u32) -> Option<&str> {
    let mut pairs = blocks.state(state)?.pairs();
    pairs.find(|(name, _)| *name == "facing").map(|(_, v)| v)
}

const fn name(side: Side) -> &'static str {
    match side {
        Side::Down => "down",
        Side::Up => "up",
        Side::North => "north",
        Side::South => "south",
        Side::West => "west",
        Side::East => "east",
    }
}
