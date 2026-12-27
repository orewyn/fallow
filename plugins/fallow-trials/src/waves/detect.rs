//! Looking for players, and the omen that they bring.

use alloc::vec::Vec;

use super::{DETECT_BUFFER, ITEM_EVERY, Tick};
use crate::room::{Cue, Phase, Room};

impl<R: Room> Tick<'_, R> {
    pub(super) fn detect(&mut self) {
        let resting = self.block.phase == Phase::Cooldown;
        if !self.room.looks() || (resting && self.block.ominous) {
            return;
        }
        let seen = self.room.players(true);
        let turned = !self.block.ominous && !seen.is_empty() && self.room.take_omen(&seen);
        if turned {
            self.turn_ominous();
        } else if resting {
            return;
        }
        let found = if self.spawner.players.is_empty() {
            seen
        } else {
            self.room.players(false)
        };
        let new: Vec<u128> = found
            .into_iter()
            .filter(|p| !self.spawner.players.contains(p))
            .collect();
        if new.is_empty() {
            return;
        }
        self.spawner.players.extend(new);
        let soonest = self.room.now() + DETECT_BUFFER;
        self.spawner.next_mob_spawns_at = self.spawner.next_mob_spawns_at.max(soonest);
        if !turned {
            self.room.cue(Cue::Detect);
        }
    }

    /// The fight starts again, against the ominous mobs.
    fn turn_ominous(&mut self) {
        self.block.ominous = true;
        for mob in core::mem::take(&mut self.spawner.mobs) {
            self.room.discard(mob.number);
        }
        let now = self.room.now();
        let ominous = &self.full.ominous;
        if !ominous.spawn_potentials.is_empty() {
            self.spawner.spawn_data = None;
            self.draw();
        }
        self.spawner.total_mobs_spawned = 0;
        self.spawner.next_mob_spawns_at = now + ominous.ticks_between_spawn;
        self.spawner.cooldown_ends_at = now + ITEM_EVERY;
        self.room.cue(Cue::Ominous);
    }
}
