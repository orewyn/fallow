//! Vaults, as vanilla's `VaultBlockEntity` runs them: they wake for a player who can
//! still be paid, show what they hold and pay each player once for a key.

mod model;
mod save;
mod stack;
#[cfg(test)]
mod tests;

use alloc::vec::Vec;

use orewyn::items::Item;

pub use model::{Config, State, Vault};
pub use stack::same_item;

/// The ticks a vault takes to unlock.
const UNLOCKING_DELAY: u64 = 14;
/// The ticks between two looks for players, and between two items it throws out.
const STEP: u64 = 20;
/// The ticks between two sounds of a refused key.
const REFUSAL_BUFFER: u64 = 15;
/// The players a vault remembers. The one paid first is forgotten first.
const MOST_REWARDED: usize = 128;

/// What players hear and see.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cue {
    /// It woke.
    Activate,
    /// It went to sleep.
    Deactivate,
    /// It took a key.
    Insert,
    /// The item is not its key.
    WrongKey,
    /// It has paid this player before.
    Paid,
    /// The shutter opened.
    Open,
    /// The shutter closed.
    Close,
    /// It threw an item out; the number is the pitch of the sound.
    Eject(f32),
}

/// The world around one vault, as the rules ask for it.
pub trait Room {
    /// The game time.
    fn now(&self) -> u64;
    /// The players within `range` who are no spectators.
    fn near(&mut self, range: f64) -> Vec<u128>;
    /// One of the items of a roll of the table, to show.
    fn show(&mut self, table: &str) -> Option<Item>;
    /// Throws the item out of the top.
    fn eject(&mut self, item: &Item);
    /// Makes a sound or an effect at the vault.
    fn cue(&mut self, cue: Cue);
}

/// One vault with its config and the block state it has.
pub struct Machine<'a, R> {
    /// What it remembers.
    pub vault: &'a mut Vault,
    /// Its settings.
    pub config: &'a Config,
    /// The state the block shows, which a tick and a key change.
    pub state: State,
    /// The world around it.
    pub room: &'a mut R,
}

impl<R: Room> Machine<'_, R> {
    /// One game tick.
    pub fn tick(&mut self) {
        let now = self.room.now();
        if self.state == State::Active && now.is_multiple_of(STEP) {
            self.cycle();
        }
        if now >= self.vault.resumes_at {
            let next = self.next();
            self.turn(next);
        }
    }

    fn next(&mut self) -> State {
        match self.state {
            State::Inactive => self.connect(self.config.activation_range),
            State::Active => self.connect(self.config.deactivation_range),
            State::Unlocking => {
                self.vault.resumes_at = self.room.now() + STEP;
                State::Ejecting
            }
            State::Ejecting => self.throw(),
        }
    }

    fn connect(&mut self, range: f64) -> State {
        self.look(range);
        self.vault.resumes_at = self.room.now() + STEP;
        if self.vault.connected.is_empty() {
            State::Inactive
        } else {
            State::Active
        }
    }

    fn look(&mut self, range: f64) {
        let mut near = self.room.near(range);
        near.retain(|p| !self.vault.rewarded.contains(p));
        near.sort_unstable();
        self.vault.connected = near;
    }

    fn throw(&mut self) -> State {
        let left = self.vault.to_eject.len();
        let progress = pitch_progress(left, self.vault.total);
        let Some(item) = self.vault.to_eject.pop() else {
            self.vault.total = 0;
            return self.connect(self.config.deactivation_range);
        };
        self.room.eject(&item);
        self.room.cue(Cue::Eject(0.8 + 0.4 * progress));
        self.vault.display = self.vault.to_eject.last().cloned();
        self.vault.resumes_at = self.room.now() + STEP;
        State::Ejecting
    }

    /// Shows another item, or none while it has nothing to give.
    fn cycle(&mut self) {
        let table = self.config.display_table.as_ref();
        let table = table.unwrap_or(&self.config.loot_table);
        self.vault.display = match self.config.key {
            Some(_) => self.room.show(table),
            None => None,
        };
    }

    /// Changes the block state, with what leaving one and entering the other do.
    fn turn(&mut self, to: State) {
        if to == self.state {
            return;
        }
        if self.state == State::Ejecting {
            self.room.cue(Cue::Close);
        }
        self.state = to;
        match to {
            State::Inactive => {
                self.vault.display = None;
                self.room.cue(Cue::Deactivate);
            }
            State::Active => {
                if self.vault.display.is_none() {
                    self.cycle();
                }
                self.room.cue(Cue::Activate);
            }
            State::Unlocking => self.room.cue(Cue::Insert),
            State::Ejecting => self.room.cue(Cue::Open),
        }
    }

    /// Whether the vault takes `item`, of which the player holds `count`, from
    /// `player`. `None` when the click is not for the vault. A refusal is heard,
    /// at most once in 15 ticks since `refused`.
    pub fn accepts(
        &mut self,
        player: u128,
        item: &Item,
        refused: &mut Option<u64>,
    ) -> Option<bool> {
        if self.state != State::Active {
            return None;
        }
        let key = self.config.key.as_ref()?;
        let fits = same_item(item, key) && item.amount() >= key.amount();
        let refusal = if !fits {
            Cue::WrongKey
        } else if self.vault.rewarded.contains(&player) {
            Cue::Paid
        } else {
            return Some(true);
        };
        let now = self.room.now();
        if refused.is_none_or(|at| now >= at + REFUSAL_BUFFER) {
            self.room.cue(refusal);
            *refused = Some(now);
        }
        Some(false)
    }

    /// Takes the key of `player` and starts to pay `items`, which are not empty.
    pub fn unlock(&mut self, player: u128, items: Vec<Item>) {
        self.vault.total = items.len();
        self.vault.to_eject = items;
        self.vault.display = self.vault.to_eject.last().cloned();
        self.vault.resumes_at = self.room.now() + UNLOCKING_DELAY;
        self.turn(State::Unlocking);
        self.vault.rewarded.push(player);
        if self.vault.rewarded.len() > MOST_REWARDED {
            self.vault.rewarded.remove(0);
        }
        self.look(self.config.deactivation_range);
    }
}

/// How far a payment of `total` items is with `left` of them still inside, from 0 to 1.
fn pitch_progress(left: usize, total: usize) -> f32 {
    let (Ok(left), Ok(total)) = (u16::try_from(left), u16::try_from(total)) else {
        return 1.0;
    };
    if total <= 1 {
        return 1.0;
    }
    1.0 - (f32::from(left) - 1.0) / (f32::from(total) - 1.0)
}
