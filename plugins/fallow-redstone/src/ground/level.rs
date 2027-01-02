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
    [1, 2, 16, 64, 512]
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
        self.in_order(|level| level.set_flagged(pos.into(), BlockState(state), bits(flags)));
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
        let done = self
            .level
            .get_mut()
            .schedule(pos.into(), delay, priority as i32 - 3);
        self.report(done);
        self.memory.scheduled.add(pos, block, self.time, delay);
    }

    fn block_event(&mut self, pos: Pos, _block: u32, id: u8, param: u8) {
        let done = self.level.get_mut().event(pos.into(), id, param);
        self.report(done);
    }

    fn destroy(&mut self, pos: Pos) {
        self.in_order(|level| level.destroy(pos.into()));
    }

    fn play(&mut self, pos: Pos, effect: Effect) {
        if let Effect::Level { event, data } = effect {
            let done = self.level.get_mut().effect(pos.into(), event, data);
            self.report(done);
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
        let known = self.memory.comparators.get(&pos).copied();
        known.unwrap_or(self.memory.unread)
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

    fn shaped(&mut self, _pos: Pos, state: u32) -> u32 {
        state
    }

    fn dried(&self, state: u32) -> u32 {
        state
    }

    fn playing(&self, pos: Pos) -> bool {
        let mut level = self.level.borrow_mut();
        // A jukebox counts the ticks of its song in its block entity while it plays.
        let data = level.block_entity(pos.into()).ok().flatten();
        data.is_some_and(|nbt| nbt.windows(SONG_TICKS.len()).any(|w| w == SONG_TICKS))
    }

    // What follows belongs to pistons, containers and test blocks, which the plugin leaves in
    // Orewyn (README.md).
    fn dispense(&mut self, _pos: Pos) {}
    fn moving(&self, _pos: Pos) -> Option<Moving> {
        None
    }
    fn set_moving(&mut self, _pos: Pos, _moving: Moving) {}
    fn remove_moving(&mut self, _pos: Pos) {}
    fn push_entities(&mut self, _pos: Pos, _moving: &Moving, _progress: f32) {}
    fn drop_resources(&mut self, _pos: Pos, _state: u32) {}
    fn container_signal(&self, pos: Pos) -> Option<u8> {
        // Of the containers, only a command block says what it holds: its success count.
        let state = self.state(pos)?;
        let name = self.engine.blocks.block_name(state)?;
        if !name.ends_with("command_block") {
            return None;
        }
        let mut level = self.level.borrow_mut();
        let data = level.block_entity(pos.into()).ok()??;
        let data = orewyn::nbt::read_unnamed(&data).ok()?;
        let count = data.get("SuccessCount").and_then(orewyn::nbt::Tag::int)?;
        u8::try_from(count.clamp(0, 15)).ok()
    }
    fn openers(&self, _pos: Pos) -> u32 {
        0
    }
}
