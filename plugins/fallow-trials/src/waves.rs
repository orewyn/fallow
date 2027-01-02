//! The states of a trial spawner, one tick at a time, as vanilla's
//! `TrialSpawnerState` runs them.

use crate::config::{Config, FullConfig, pick};
use crate::data::{Mob, Spawner};
use crate::room::{Block, Cue, Hover, Offer, Phase, Room};

/// The ticks from the death of the last mob to the open shutter.
const OPEN_AFTER: u64 = 40;
/// The ticks between two rewards.
const EJECT_EVERY: u64 = 30;
/// The ticks between two items on an ominous fight.
const ITEM_EVERY: u64 = 160;
/// The fewest ticks an item hovers, and how many more it may, as vanilla's
/// `OminousItemSpawner`.
const HOVER: (u64, u64) = (60, 61);
/// The ticks from the warning sound to the drop.
const WARN_BEFORE: u64 = 36;
/// The ticks a new player delays the next mob.
const DETECT_BUFFER: u64 = 40;

mod detect;
mod pay;

struct Tick<'a, R> {
    spawner: &'a mut Spawner,
    block: &'a mut Block,
    full: &'a FullConfig,
    room: &'a mut R,
}

/// One tick of the spawner.
pub fn tick<R: Room>(spawner: &mut Spawner, block: &mut Block, full: &FullConfig, room: &mut R) {
    let mut t = Tick {
        spawner,
        block,
        full,
        room,
    };
    t.bury();
    t.land();
    t.block.phase = match t.block.phase {
        Phase::Inactive => t.sleep(),
        Phase::WaitingForPlayers => t.wait(),
        Phase::Active => t.fight(),
        Phase::WaitingForRewardEjection => t.open(),
        Phase::EjectingReward => t.reward(),
        Phase::Cooldown => t.rest(),
    };
}

impl<R: Room> Tick<'_, R> {
    fn config(&self) -> &Config {
        self.full.active(self.block.ominous)
    }

    /// Forgets the mobs that died; the next one waits from now.
    fn bury(&mut self) {
        let now = self.room.now();
        let before = self.spawner.mobs.len();
        // A mob shows in reads a tick after it was spawned.
        self.spawner
            .mobs
            .retain(|m| m.spawned_at + 2 > now || !self.room.gone(m.number));
        if self.spawner.mobs.len() < before {
            self.spawner.next_mob_spawns_at = now + self.config().ticks_between_spawn;
        }
    }

    /// Draws the next mob if there is none, and says whether there is one.
    fn has_mob(&mut self) -> bool {
        if self.spawner.spawn_data.is_none() {
            self.draw();
        }
        let data = self.spawner.spawn_data.as_ref();
        data.is_some_and(|d| d.pointer("/entity/id").is_some())
            || !self.config().spawn_potentials.is_empty()
    }

    fn draw(&mut self) {
        let potentials = &self.full.active(self.block.ominous).spawn_potentials;
        if let Some(data) = pick(potentials, |n| self.room.below(n)) {
            self.spawner.spawn_data = Some(data.clone());
        }
    }

    fn sleep(&mut self) -> Phase {
        if self.has_mob() {
            Phase::WaitingForPlayers
        } else {
            Phase::Inactive
        }
    }

    fn forget_players(&mut self) {
        let s = &mut *self.spawner;
        s.players.clear();
        (
            s.total_mobs_spawned,
            s.next_mob_spawns_at,
            s.cooldown_ends_at,
        ) = (0, 0, 0);
    }

    fn wait(&mut self) -> Phase {
        if !self.room.allowed() {
            self.forget_players();
        } else if !self.has_mob() {
            return Phase::Inactive;
        } else {
            self.detect();
            if !self.spawner.players.is_empty() {
                return Phase::Active;
            }
        }
        Phase::WaitingForPlayers
    }

    fn fight(&mut self) -> Phase {
        if !self.room.allowed() {
            self.forget_players();
            return Phase::WaitingForPlayers;
        }
        if !self.has_mob() {
            return Phase::Inactive;
        }
        let additional = self.spawner.players.len().saturating_sub(1);
        self.detect();
        if self.block.ominous {
            self.rain();
        }
        let config = self.full.active(self.block.ominous);
        if self.spawner.total_mobs_spawned >= config.target_total(additional) {
            if self.spawner.mobs.is_empty() {
                let now = self.room.now();
                self.spawner.cooldown_ends_at = now + self.full.target_cooldown_length;
                (
                    self.spawner.total_mobs_spawned,
                    self.spawner.next_mob_spawns_at,
                ) = (0, 0);
                return Phase::WaitingForRewardEjection;
            }
        } else if self.room.now() >= self.spawner.next_mob_spawns_at
            && (self.spawner.mobs.len() as u64) < config.target_simultaneous(additional)
        {
            self.spawn();
        }
        Phase::Active
    }

    fn spawn(&mut self) {
        let config = self.full.active(self.block.ominous);
        let data = self.spawner.spawn_data.as_ref();
        let id = data.and_then(|d| d.pointer("/entity/id")?.as_str());
        let Some(id) = id else {
            return;
        };
        let equipment = data.and_then(|d| d.pointer("/equipment/loot_table")?.as_str());
        let offer = Offer {
            kind: id.strip_prefix("minecraft:").unwrap_or(id),
            equipment,
        };
        let Some(number) = self.room.spawn(config, offer) else {
            return;
        };
        let now = self.room.now();
        self.spawner.mobs.push(Mob {
            number,
            spawned_at: now,
        });
        self.spawner.total_mobs_spawned += 1;
        self.spawner.next_mob_spawns_at = now + config.ticks_between_spawn;
        self.room.cue(Cue::Spawn);
        self.draw();
    }

    /// The items that fall on an ominous fight.
    fn rain(&mut self) {
        let now = self.room.now();
        if now < self.spawner.cooldown_ends_at {
            return;
        }
        let table = &self.full.ominous.items_to_drop_when_ominous;
        let (mobs, players) = (&self.spawner.mobs, &self.spawner.players);
        match self.room.hover(table, mobs, players) {
            Hover::NoPlace => return,
            Hover::Nothing => {}
            Hover::Item(mut falling) => {
                falling.drops_at = now + HOVER.0 + self.room.below(HOVER.1);
                self.spawner.falling = Some(falling);
            }
        }
        self.spawner.cooldown_ends_at = now + ITEM_EVERY;
    }

    /// Warns of the hovering item and drops it when its time has come, also
    /// when the fight is over.
    fn land(&mut self) {
        let Some(falling) = self.spawner.falling else {
            return;
        };
        let now = self.room.now();
        if now + WARN_BEFORE == falling.drops_at {
            self.room.cue(Cue::ItemSoon);
        }
        if now >= falling.drops_at {
            let table = &self.full.ominous.items_to_drop_when_ominous;
            self.room.fall(table, &falling);
            self.spawner.falling = None;
        }
    }
}

#[cfg(test)]
mod tests;
