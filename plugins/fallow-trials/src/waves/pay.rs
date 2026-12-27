//! The rewards of a beaten fight and the rest after them.

use super::{EJECT_EVERY, OPEN_AFTER, Tick};
use crate::config::pick;
use crate::room::{Cue, Phase, Room};

impl<R: Room> Tick<'_, R> {
    /// The tick the last mob of the fight was counted dead.
    const fn rest_started(&self) -> u64 {
        let ends = self.spawner.cooldown_ends_at;
        ends.saturating_sub(self.full.target_cooldown_length)
    }

    pub(super) fn open(&mut self) -> Phase {
        if self.room.now() < self.rest_started() + OPEN_AFTER {
            return Phase::WaitingForRewardEjection;
        }
        self.room.cue(Cue::Open);
        Phase::EjectingReward
    }

    pub(super) fn reward(&mut self) -> Phase {
        let since = self.room.now().saturating_sub(self.rest_started());
        if !since.is_multiple_of(EJECT_EVERY) {
            return Phase::EjectingReward;
        }
        if self.spawner.players.is_empty() {
            self.room.cue(Cue::Close);
            self.spawner.ejecting_loot_table = None;
            return Phase::Cooldown;
        }
        if self.spawner.ejecting_loot_table.is_none() {
            let tables = &self.full.active(self.block.ominous).loot_tables_to_eject;
            let table = pick(tables, |n| self.room.below(n));
            self.spawner.ejecting_loot_table = table.cloned();
        }
        if let Some(table) = &self.spawner.ejecting_loot_table {
            self.room.eject(table);
        }
        self.spawner.players.remove(0);
        Phase::EjectingReward
    }

    pub(super) fn rest(&mut self) -> Phase {
        self.detect();
        if !self.spawner.players.is_empty() {
            (
                self.spawner.total_mobs_spawned,
                self.spawner.next_mob_spawns_at,
            ) = (0, 0);
            return Phase::Active;
        }
        if self.room.now() < self.spawner.cooldown_ends_at {
            return Phase::Cooldown;
        }
        self.block.ominous = false;
        self.spawner.mobs.clear();
        self.spawner.spawn_data = None;
        self.forget_players();
        Phase::WaitingForPlayers
    }
}
