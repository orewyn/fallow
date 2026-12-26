//! The world as the engine changes and reads it.

use orewyn::chunks::behaviour::{
    BlockLevel, BlockView, Effect, Flags, LiveBlocks, Moving, Pos, Pressing, Side, TorchToggles,
    TouchBox,
};
use orewyn::chunks::ticks::TickPriority;
use orewyn::prelude::*;

use super::{DEPTH, Ground, place};

impl BlockView for Ground<'_, '_> {
    fn state(&self, pos: Pos) -> Option<u32> {
        self.level.borrow_mut().get(place(pos)).map(|s| s.0)
    }
}

impl BlockLevel for Ground<'_, '_> {
    fn set(&mut self, pos: Pos, state: u32, _flags: Flags) {
        // The SDK always sets with the neighbours and the clients told.
        let done = self.level.get_mut().set(place(pos), BlockState(state));
        self.report(done);
    }

    fn update_neighbours(&mut self, pos: Pos, block: u32, except: Option<Side>) {
        for side in Side::NEIGHBOUR_ORDER {
            if Some(side) != except {
                self.notify(side.from(pos), block);
            }
        }
    }

    fn notify(&mut self, pos: Pos, block: u32) {
        if self.mine(pos).is_none() {
            return;
        }
        if self.depth >= DEPTH {
            self.later.push((pos, block));
            return;
        }
        self.depth += 1;
        let live = &self.engine.live;
        live.neighbour_changed(self, pos, block);
        self.depth -= 1;
    }

    fn shape_update(&mut self, pos: Pos, side: Side) {
        if self.depth < DEPTH {
            self.depth += 1;
            self.reshape(pos, &[side]);
            self.depth -= 1;
        }
    }

    fn schedule_tick(&mut self, pos: Pos, _block: u32, delay: u32, priority: TickPriority) {
        let done = self
            .level
            .get_mut()
            .schedule(place(pos), delay, priority as i32 - 3);
        self.report(done);
        self.memory.scheduled.insert(pos);
    }

    fn block_event(&mut self, pos: Pos, _block: u32, id: u8, param: u8) {
        let done = self.level.get_mut().event(place(pos), id, param);
        self.report(done);
    }

    fn destroy(&mut self, pos: Pos) {
        let done = self.level.get_mut().destroy(place(pos));
        self.report(done);
    }

    fn play(&mut self, pos: Pos, effect: Effect) {
        if let Effect::Level { event, data } = effect {
            let done = self.level.get_mut().effect(place(pos), event, data);
            self.report(done);
        }
    }

    fn has_tick(&self, pos: Pos, _block: u32) -> bool {
        self.memory.scheduled.contains(&pos)
    }

    fn game_time(&self) -> u64 {
        self.time
    }

    fn torch_toggles(&mut self) -> &mut TorchToggles {
        &mut self.memory.toggles
    }

    fn comparator_output(&self, pos: Pos) -> u8 {
        self.memory.comparators.get(&pos).copied().unwrap_or(0)
    }

    fn set_comparator_output(&mut self, pos: Pos, output: u8) {
        self.memory.comparators.insert(pos, output);
    }

    /// The SDK counts no entities: one is on a block that was touched in the last two ticks.
    fn entities_on(&self, pos: Pos, _area: TouchBox, _kind: Pressing) -> u32 {
        let touched = self.memory.touched.get(&pos);
        u32::from(touched.is_some_and(|&at| self.time.saturating_sub(at) <= 2))
    }

    fn height(&self) -> (i32, i32) {
        // ponytail: the height of the overworld. Upgrade path: the dimension over the SDK.
        (-64, 319)
    }

    fn in_tick(&self) -> bool {
        true
    }

    fn will_tick(&self, _pos: Pos) -> bool {
        false
    }

    fn shaped(&mut self, _pos: Pos, state: u32) -> u32 {
        state
    }

    fn dried(&self, state: u32) -> u32 {
        state
    }

    // What follows belongs to pistons, containers and test blocks, which the plugin leaves in
    // orewyn (README.md).
    fn dispense(&mut self, _pos: Pos) {}
    fn moving(&self, _pos: Pos) -> Option<Moving> {
        None
    }
    fn set_moving(&mut self, _pos: Pos, _moving: Moving) {}
    fn remove_moving(&mut self, _pos: Pos) {}
    fn push_entities(&mut self, _pos: Pos, _moving: &Moving, _progress: f32) {}
    fn drop_resources(&mut self, _pos: Pos, _state: u32) {}
    fn container_signal(&self, _pos: Pos) -> Option<u8> {
        None
    }
    fn openers(&self, _pos: Pos) -> u32 {
        0
    }
    fn playing(&self, _pos: Pos) -> bool {
        false
    }
}
