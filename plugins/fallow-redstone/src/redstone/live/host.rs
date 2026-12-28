//! The engine's [`Host`] over the level of the kernel.

use orewyn::chunks::BlockPos;
use orewyn::chunks::behaviour::{
    BlockLevel, Effect, Moving, Pressing, Pushing, TorchToggles, TouchBox,
};
use orewyn::chunks::ticks::TickPriority;

use super::RedstoneLive;
use crate::redstone::{BlockId, Direction, Entities, Flags, Host, Noise, Support};

/// A level seen as the engine's host, for the length of one hook.
pub(super) struct LevelHost<'a> {
    pub level: &'a mut dyn BlockLevel,
    pub live: &'a RedstoneLive,
}

impl Host for LevelHost<'_> {
    fn state(&self, pos: BlockPos) -> u32 {
        self.level.state(pos.into()).unwrap_or(self.live.engine.air)
    }

    fn loaded(&self, pos: BlockPos) -> bool {
        self.level.state(pos.into()).is_some()
    }

    fn daylight(&self, pos: BlockPos) -> (i32, f32) {
        let sky = self.level.light(pos.into()).map_or(0, |(sky, _)| sky);
        let darken = i32::from(self.level.sky_darken());
        (i32::from(sky) - darken, self.level.sun_angle())
    }

    fn dried(&self, state: u32) -> u32 {
        self.level.dried(state)
    }

    fn set_state(&mut self, pos: BlockPos, state: u32, flags: Flags) {
        self.level.set(pos.into(), state, flags);
    }

    fn dispense(&mut self, pos: BlockPos) {
        self.level.dispense(pos.into());
    }

    fn structure_input(&mut self, pos: BlockPos, powered: bool) {
        self.level.structure_input(pos.into(), powered);
    }

    fn destroy(&mut self, pos: BlockPos) {
        self.level.destroy(pos.into());
    }

    fn update_neighbors(&mut self, pos: BlockPos, source: BlockId) {
        self.level.update_neighbours(pos.into(), source.0, None);
    }

    fn update_neighbors_except(&mut self, pos: BlockPos, source: BlockId, except: Direction) {
        self.level
            .update_neighbours(pos.into(), source.0, Some(except.side()));
    }

    fn neighbor_changed(&mut self, pos: BlockPos, source: BlockId) {
        self.level.notify(pos.into(), source.0);
    }

    fn shape_update(&mut self, pos: BlockPos, dir: Direction, _neighbor: BlockPos) {
        self.level.shape_update(pos.into(), dir.side());
    }

    fn schedule_tick(&mut self, pos: BlockPos, block: BlockId, delay: u32, priority: TickPriority) {
        // The block at the position may not be the one yet: a piston's block that arrives
        // asks while the moving block is still there.
        self.level
            .schedule_tick(pos.into(), block.0, delay, priority);
    }

    fn will_tick_this_tick(&self, pos: BlockPos, _: BlockId) -> bool {
        self.level.will_tick(pos.into())
    }

    fn has_scheduled_tick(&self, pos: BlockPos, block: BlockId) -> bool {
        self.level.has_tick(pos.into(), block.0)
    }

    fn game_time(&self) -> u64 {
        self.level.game_time()
    }

    fn torch_toggles(&mut self) -> &mut TorchToggles {
        self.level.torch_toggles()
    }

    fn is_conductor(&self, _pos: BlockPos, state: u32) -> bool {
        self.live.shape(state).conductor
    }

    fn is_face_sturdy(&self, pos: BlockPos, face: Direction, support: Support) -> bool {
        let row = match support {
            Support::Full => 0,
            Support::Rigid => 1,
            Support::Center => 2,
        };
        let face = Direction::ALL.iter().position(|d| *d == face).unwrap_or(0);
        self.live.shape(Host::state(self, pos)).sturdy & (1 << (row * 6 + face)) != 0
    }

    fn container_signal(&self, pos: BlockPos, _face: Direction) -> Option<u8> {
        // The level knows what a container or the cart on a detector rail holds.
        let level = self.level.container_signal(pos.into());
        level.or_else(|| self.live.analog(Host::state(self, pos)).signal())
    }

    fn output_changed(&mut self, pos: BlockPos) {
        let source = self.live.engine.block_of(Host::state(self, pos));
        self.live.tell_comparators(self.level, pos, source);
    }

    // ponytail: no item frames yet. Upgrade path: the item frame entities of milestone 0.3.
    fn frame_signal(&self, _pos: BlockPos, _facing: Direction) -> Option<u8> {
        None
    }

    fn noise(&mut self, pos: BlockPos, noise: Noise) {
        if let Some(effect) = self.live.noise(noise) {
            self.level.play(pos.into(), effect);
        }
    }

    fn instrument(&self, state: u32) -> u8 {
        self.live.shape(state).instrument
    }

    fn openers(&self, pos: BlockPos) -> u32 {
        self.level.openers(pos.into())
    }

    fn test_powered(&self, pos: BlockPos) -> bool {
        self.level.test_powered(pos.into())
    }

    fn test_input(&mut self, pos: BlockPos, powered: bool) {
        self.level.test_input(pos.into(), powered);
    }

    fn playing(&self, pos: BlockPos) -> bool {
        self.level.playing(pos.into())
    }

    fn comparator_output(&self, pos: BlockPos) -> u8 {
        self.level.comparator_output(pos.into())
    }

    fn set_comparator_output(&mut self, pos: BlockPos, output: u8) {
        self.level.set_comparator_output(pos.into(), output);
    }

    fn entity_count(&self, pos: BlockPos, area: TouchBox, kind: Entities) -> u32 {
        let kind = match kind {
            Entities::All => Pressing::All,
            Entities::Living => Pressing::Living,
            Entities::Arrows => Pressing::Arrows,
            Entities::Minecarts => Pressing::Minecarts,
            Entities::Standing => Pressing::Standing,
        };
        self.level.entities_on(pos.into(), area, kind)
    }

    fn pushing(&self, state: u32) -> Pushing {
        self.live.shape(state).pushing
    }

    // ponytail: pistons ignore the world border. Upgrade path: the border of the world in
    // [`BlockLevel`].
    fn within_border(&self, _pos: BlockPos) -> bool {
        true
    }

    fn height(&self) -> (i32, i32) {
        self.level.height()
    }

    fn shaped(&mut self, pos: BlockPos, state: u32) -> u32 {
        self.level.shaped(pos.into(), state)
    }

    fn drop_resources(&mut self, pos: BlockPos, state: u32) {
        self.level.drop_resources(pos.into(), state);
    }

    fn block_event(&mut self, pos: BlockPos, block: BlockId, id: u8, param: u8) {
        self.level.block_event(pos.into(), block.0, id, param);
    }

    fn in_tick(&self) -> bool {
        self.level.in_tick()
    }

    fn moving(&self, pos: BlockPos) -> Option<Moving> {
        self.level.moving(pos.into())
    }

    fn set_moving(&mut self, pos: BlockPos, moving: Moving) {
        self.level.set_moving(pos.into(), moving);
    }

    fn remove_moving(&mut self, pos: BlockPos) {
        self.level.remove_moving(pos.into());
    }

    fn push_entities(&mut self, pos: BlockPos, moving: &Moving, progress: f32) {
        self.level.push_entities(pos.into(), moving, progress);
    }

    fn piston_sound(&mut self, pos: BlockPos, extends: bool) {
        if let Some(pistons) = self.live.pistons {
            let [extend, contract] = pistons.sounds;
            let sound = if extends { extend } else { contract };
            self.level.play(pos.into(), Effect::Sound(sound));
        }
    }

    fn prime_tnt(&mut self, pos: BlockPos) -> bool {
        self.level.prime_tnt(pos.into())
    }
}
