//! The world as the engine changes and reads it.

use orewyn::chunks::behaviour::{
    BlockLevel, BlockView, Effect, Flags, LiveBlocks, Moving, Pos, Pressing, Side, TorchToggles,
    TouchBox,
};
use orewyn::chunks::ticks::TickPriority;
use orewyn::prelude::*;

use super::{DEPTH, Ground, sky};

/// The name of the tag of a jukebox that plays.
const SONG_TICKS: &[u8] = b"ticks_since_song_started";

/// The flags as vanilla writes them.
fn bits(flags: Flags) -> u32 {
    [1, 2, 4, 16, 32, 64, 128, 256, 512]
        .into_iter()
        .filter(|&bit| flags.has(Flags::new(bit)))
        .map(u32::from)
        .sum()
}

impl BlockView for Ground<'_, '_> {
    fn state(&self, pos: Pos) -> Option<u32> {
        self.level.borrow_mut().get(pos.into()).map(|s| s.0)
    }

    fn light(&self, pos: Pos) -> Option<(u8, u8)> {
        sky::light(self.ctx, self.level.borrow().world(), pos.into())
    }

    fn sky_darken(&self) -> u8 {
        sky::darken(self.ctx, self.level.borrow().world())
    }

    fn sun_angle(&self) -> f32 {
        sky::sun_angle(self.ctx, self.level.borrow().world())
    }
}

impl BlockLevel for Ground<'_, '_> {
    fn set(&mut self, pos: Pos, state: u32, flags: Flags) {
        // Vanilla's flag of a block that a piston moves.
        let moved = flags.has(Flags::new(64)).then_some(pos);
        self.in_order(moved, |level| {
            level.set_flagged(pos.into(), BlockState(state), bits(flags))
        });
        self.arrived(pos);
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
            self.notify_core(pos, block);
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
            self.reshape(pos, side);
            self.depth -= 1;
        }
    }

    fn schedule_tick(&mut self, pos: Pos, block: u32, delay: u32, priority: TickPriority) {
        self.memory.scheduled.add(pos, block, self.time, delay);
        // A block that arrives from a piston asks while the moving block is still there, and
        // Orewyn schedules a tick for the block that it finds.
        let found = self
            .state(pos)
            .map(|state| self.engine.live.block_of(state));
        if found == Some(block) {
            self.schedule(pos, delay, priority);
        } else {
            self.early.push((pos, delay, priority));
        }
    }

    fn block_event(&mut self, pos: Pos, _block: u32, id: u8, param: u8) {
        let done = self.level.get_mut().event(pos.into(), id, param);
        self.report(done);
    }

    fn destroy(&mut self, pos: Pos) {
        self.in_order(None, |level| level.destroy(pos.into()));
    }

    fn play(&mut self, pos: Pos, effect: Effect) {
        match effect {
            Effect::Level { event, data } => {
                let done = self.level.get_mut().effect(pos.into(), event, data);
                self.report(done);
            }
            Effect::Sound(sound) => self.sound(pos, sound),
            _ => {}
        }
    }

    fn has_tick(&self, pos: Pos, block: u32) -> bool {
        self.memory.scheduled.has(pos, block, self.time)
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

    fn entities_on(&self, pos: Pos, area: TouchBox, kind: Pressing) -> u32 {
        let mut level = self.level.borrow_mut();
        // Fails only without `host:entities/read`, which the manifest requests.
        let n = level.entities_on(pos.into(), kind, area.min, area.max);
        n.unwrap_or(0)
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

    fn shaped(&mut self, pos: Pos, state: u32) -> u32 {
        self.shape_at(pos, state)
    }

    fn dried(&self, state: u32) -> u32 {
        self.engine.blocks.dried(state)
    }

    fn playing(&self, pos: Pos) -> bool {
        let mut level = self.level.borrow_mut();
        // A jukebox counts the ticks of its song in its block entity while it plays.
        let data = level.block_entity(pos.into()).ok().flatten();
        data.is_some_and(|nbt| nbt.windows(SONG_TICKS.len()).any(|w| w == SONG_TICKS))
    }

    fn moving(&self, pos: Pos) -> Option<Moving> {
        self.moving_at(pos)
    }

    fn set_moving(&mut self, pos: Pos, moving: Moving) {
        self.start_moving(pos, moving);
    }

    fn remove_moving(&mut self, pos: Pos) {
        let done = self.level.get_mut().remove_moving(pos.into());
        self.report(done);
    }

    fn push_entities(&mut self, pos: Pos, moving: &Moving, progress: f32) {
        self.push(pos, moving, progress);
    }

    fn drop_resources(&mut self, pos: Pos, state: u32) {
        let done = self
            .level
            .get_mut()
            .drop_resources(pos.into(), BlockState(state));
        self.report(done);
    }

    // What follows belongs to containers and test blocks, which the plugin leaves in Orewyn
    // (README.md).
    fn dispense(&mut self, _pos: Pos) {}
    fn container_signal(&self, _pos: Pos) -> Option<u8> {
        None
    }
    fn openers(&self, _pos: Pos) -> u32 {
        0
    }
}
