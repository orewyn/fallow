//! The level of the plugin as the engine's [`BlockLevel`]. Updates run in the plugin, depth
//! first; what the engine cannot read over the public SDK answers as if it were not there.

use alloc::format;
use core::cell::RefCell;

use orewyn::blocks::Level;
use orewyn::chunks::behaviour::{BlockLevel, BlockView, Flags, LiveBlocks, Pos, Side};
use orewyn::chunks::ticks::TickPriority;
use orewyn::prelude::*;

mod inside;
mod level;
mod pistons;
mod sky;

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
    /// Ticks of a block that is not there yet: its place, delay and priority.
    early: Vec<(Pos, u32, TickPriority)>,
}

impl<'a, 'l> Ground<'a, 'l> {
    pub(crate) fn new(
        ctx: &'a mut Ctx,
        level: &'a mut Level<'l>,
        engine: &'a Engine,
        memory: &'a mut Memory,
    ) -> Self {
        let time = ctx.game_time(level.world()).unwrap_or(0);
        Self {
            ctx,
            level: RefCell::new(level),
            engine,
            memory,
            time,
            depth: 0,
            later: Vec::new(),
            early: Vec::new(),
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

    /// Tells a block that the plugin does not claim, such as a note block, through Orewyn. A set
    /// that tells the clients only, as dust makes, does not.
    fn notify_core(&mut self, pos: Pos, block: u32) {
        let blocks = &self.engine.blocks;
        let Some(source) = blocks.default_of(block) else {
            return;
        };
        if self.state(pos).is_none_or(|state| blocks.is_air(state)) {
            return;
        }
        self.in_order(None, |level| level.notify(pos.into(), BlockState(source)));
    }

    fn report(&mut self, done: Result<(), Error>) {
        if let Err(e) = done {
            self.ctx
                .warn(format!("a circuit could not change the world: {e}"));
        }
    }

    /// Schedules the tick of the block that is at `pos`.
    fn schedule(&mut self, pos: Pos, delay: u32, priority: TickPriority) {
        let level = self.level.get_mut();
        let done = level.schedule(pos.into(), delay, priority as i32 - 3);
        self.report(done);
    }

    /// Schedules the ticks that waited for the block at `pos` to be there.
    fn arrived(&mut self, pos: Pos) {
        let mut due = Vec::new();
        self.early.retain(|&(at, delay, priority)| {
            if at == pos {
                due.push((delay, priority));
            }
            at != pos
        });
        for (delay, priority) in due {
            self.schedule(pos, delay, priority);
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

    /// Asks the block at `pos` for its shape after its neighbour on `side` changed.
    pub(crate) fn reshape(&mut self, pos: Pos, side: Side) {
        let Some(state) = self.mine(pos) else {
            return;
        };
        let engine = self.engine;
        let air = engine.blocks.state_id("minecraft:air", &[]).unwrap_or(0);
        let next = engine.live.update_shape(self, pos, state, side);
        if next == air {
            self.destroy(pos);
        } else if next != state {
            self.set(pos, next, Flags::SHAPES);
        }
    }

    /// The block at `pos` is told that the block of `source` changed.
    pub(crate) fn told(&mut self, pos: Pos, source: u32) {
        let live = &self.engine.live;
        let block = live.block_of(source);
        live.neighbour_changed(self, pos, block);
    }

    /// The block of `old` is gone from `pos`.
    pub(crate) fn gone(&mut self, pos: Pos, old: u32, moved: bool) {
        self.memory.comparators.remove(&pos);
        let live = &self.engine.live;
        live.removed(self, pos, old, moved);
        // Dust one step up or down that pointed at dust here looks again.
        live.indirect_shapes(self, pos, old);
    }

    /// The hooks of a block that was set in place of `old`. Only a block that a player placed
    /// takes its state from its surroundings and hears itself, as in vanilla: one that a
    /// command or a plugin set keeps what it was given.
    pub(crate) fn placed(&mut self, engine: &Engine, pos: Pos, old: u32, by_hand: bool) {
        let Some(state) = self.mine(pos) else {
            return;
        };
        let blocks = &engine.blocks;
        let new = blocks.block_name(old) != blocks.block_name(state);
        // Dust connects however it is set.
        if new && (by_hand || blocks.block_name(state) == Some("minecraft:redstone_wire")) {
            let connected = engine.live.placement_state(self, pos, state);
            if connected != state {
                self.set(pos, connected, Flags::ALL);
            }
        }
        engine.live.placed(self, pos, old);
        engine.live.indirect_shapes(self, pos, state);
        if new && by_hand {
            engine.live.placed_by(self, pos);
            engine.live.neighbour_changed(self, pos, u32::MAX);
        }
    }
}
