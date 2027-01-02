//! What a spawner shows and what the rules ask of the world around it.

use alloc::vec::Vec;

use crate::config::Config;
use crate::data::{Falling, Mob};

/// The `trial_spawner_state` of the block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// It has no mob to spawn.
    Inactive,
    /// It waits for a player.
    WaitingForPlayers,
    /// A fight runs.
    Active,
    /// All mobs are dead and the shutter is closed.
    WaitingForRewardEjection,
    /// It throws out its rewards.
    EjectingReward,
    /// It rests.
    Cooldown,
}

impl Phase {
    const ALL: [(Self, &str); 6] = [
        (Self::Inactive, "inactive"),
        (Self::WaitingForPlayers, "waiting_for_players"),
        (Self::Active, "active"),
        (
            Self::WaitingForRewardEjection,
            "waiting_for_reward_ejection",
        ),
        (Self::EjectingReward, "ejecting_reward"),
        (Self::Cooldown, "cooldown"),
    ];

    /// The phase with this value of the block property.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.iter().find(|(_, n)| *n == name).map(|p| p.0)
    }

    /// The value of the block property.
    #[must_use]
    pub fn name(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|p| p.0 == self)
            .map_or("inactive", |p| p.1)
    }
}

/// What the block of a spawner shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block {
    /// Its state.
    pub phase: Phase,
    /// Whether it is ominous.
    pub ominous: bool,
}

/// What players hear.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    /// A player joined the fight.
    Detect,
    /// The spawner turned ominous.
    Ominous,
    /// A mob appeared.
    Spawn,
    /// The hovering item is about to drop.
    ItemSoon,
    /// The shutter opened.
    Open,
    /// The shutter closed.
    Close,
}

/// The mob that a spawner sends next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offer<'a> {
    /// Its type, without `minecraft:`.
    pub kind: &'a str,
    /// The loot table of its gear.
    pub equipment: Option<&'a str>,
}

/// What became of the next item of an ominous fight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hover {
    /// There was no place for it.
    NoPlace,
    /// The table gave nothing.
    Nothing,
    /// It hovers; the rules say when it drops.
    Item(Falling),
}

/// The world around one spawner, as the rules ask for it.
pub trait Room {
    /// The game time.
    fn now(&self) -> u64;
    /// Whether the difficulty and the game rules let a spawner work.
    fn allowed(&mut self) -> bool;
    /// Whether this tick looks for players, which vanilla does every 20.
    fn looks(&self) -> bool;
    /// The players in range who can fight, with `sight` only those it sees.
    fn players(&mut self, sight: bool) -> Vec<u128>;
    /// Whether one of `players` has Trial Omen, or Bad Omen, which this turns
    /// into Trial Omen.
    fn take_omen(&mut self, players: &[u128]) -> bool;
    /// Spawns the offered mob near the spawner and gives its number, or `None`
    /// when the drawn place has no room.
    fn spawn(&mut self, config: &Config, offer: Offer<'_>) -> Option<u32>;
    /// Whether the mob is dead or far away.
    fn gone(&mut self, mob: u32) -> bool;
    /// Takes the mob away, without drops.
    fn discard(&mut self, mob: u32);
    /// Throws the stacks of one roll of the loot table out of the top.
    fn eject(&mut self, table: &str);
    /// Shows an item of the table over a mob or a player of the fight.
    fn hover(&mut self, table: &str, mobs: &[Mob], players: &[u128]) -> Hover;
    /// Takes the hovering spawner away and drops its item of the table.
    fn fall(&mut self, table: &str, falling: &Falling);
    /// Makes a sound at the spawner.
    fn cue(&mut self, cue: Cue);
    /// A number under `bound`.
    fn below(&mut self, bound: u64) -> u64;
}
