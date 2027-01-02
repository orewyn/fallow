//! The sounds of note blocks, bells, copper bulbs, shelves, big dripleaves and TNT, which Orewyn plays by name.

use alloc::format;

use orewyn::chunks::behaviour::{Pos, Signals, Sound as Noise};
use orewyn::prelude::*;

use super::Ground;

/// The sounds, whose index is the ID that the engine knows each by. The first ones are the
/// note block instruments in vanilla's order. A custom head, the last, has none.
const SOUNDS: [&str; 35] = [
    "block.note_block.harp",
    "block.note_block.basedrum",
    "block.note_block.snare",
    "block.note_block.hat",
    "block.note_block.bass",
    "block.note_block.flute",
    "block.note_block.bell",
    "block.note_block.guitar",
    "block.note_block.chime",
    "block.note_block.xylophone",
    "block.note_block.iron_xylophone",
    "block.note_block.cow_bell",
    "block.note_block.didgeridoo",
    "block.note_block.bit",
    "block.note_block.banjo",
    "block.note_block.pling",
    "block.note_block.trumpet",
    "block.note_block.trumpet_exposed",
    "block.note_block.trumpet_oxidized",
    "block.note_block.trumpet_weathered",
    "block.note_block.imitate.zombie",
    "block.note_block.imitate.skeleton",
    "block.note_block.imitate.creeper",
    "block.note_block.imitate.ender_dragon",
    "block.note_block.imitate.wither_skeleton",
    "block.note_block.imitate.piglin",
    "",
    "block.bell.use",
    "block.copper_bulb.turn_off",
    "block.copper_bulb.turn_on",
    "block.shelf.deactivate",
    "block.shelf.activate",
    "entity.tnt.primed",
    "block.big_dripleaf.tilt_down",
    "block.big_dripleaf.tilt_up",
];
/// The first [`SOUNDS`] that is no note.
const NOTES: u32 = 27;
const TNT: u32 = 32;

/// What the engine is told it sounds like. The plugin shows block events by block state, so
/// the block IDs are not read.
pub(crate) fn signals() -> Signals {
    Signals {
        notes: core::array::from_fn(|i| {
            let id = u32::try_from(i).unwrap_or(NOTES);
            SOUNDS
                .get(i)
                .filter(|name| id < NOTES && !name.is_empty())
                .map(|_| id)
        }),
        bell: NOTES,
        bulb: [28, 29],
        shelf: [30, 31],
        dripleaf: [33, 34],
        note_block: 0,
        bell_block: 0,
    }
}

impl Ground<'_, '_> {
    /// Plays `noise` at the block at `pos` to those near it.
    pub(super) fn sound(&mut self, pos: Pos, noise: Noise, category: SoundCategory) {
        let Some(name) = usize::try_from(noise.id).ok().and_then(|i| SOUNDS.get(i)) else {
            return;
        };
        let sound = Sound::new(name)
            .category(category)
            .volume(noise.volume)
            .pitch(noise.pitch);
        let at = BlockPos::from(pos);
        let centre = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
        let world = self.level.get_mut().world();
        let done = self.ctx.play_sound_at(world, &sound, centre);
        self.report(done);
    }

    /// Primes the TNT at `pos`, unless the rules of the world let none explode.
    pub(super) fn prime(&mut self, pos: Pos) -> bool {
        let world = self.level.get_mut().world();
        let explodes = self.ctx.game_rule(world, "tnt_explodes");
        if !explodes.is_ok_and(|value| value == "true") {
            return false;
        }
        if let Err(e) = self.ctx.spawn_tnt(world, pos, 80, None) {
            self.ctx.warn(format!("a circuit could not prime TNT: {e}"));
            return false;
        }
        let primed = Noise {
            id: TNT,
            volume: 1.0,
            pitch: 1.0,
            vary: orewyn::chunks::behaviour::Vary::No,
        };
        self.sound(pos, primed, SoundCategory::Block);
        true
    }
}
