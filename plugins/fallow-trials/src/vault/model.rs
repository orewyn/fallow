//! What a vault is: its block state, its settings and what it remembers.

use alloc::string::String;
use alloc::vec::Vec;

use orewyn::items::Item;

/// The `vault_state` of the block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// No player who can be paid is near.
    Inactive,
    /// It shows its items and takes a key.
    Active,
    /// It took a key.
    Unlocking,
    /// It throws out what it paid.
    Ejecting,
}

impl State {
    const ALL: [(Self, &str); 4] = [
        (Self::Inactive, "inactive"),
        (Self::Active, "active"),
        (Self::Unlocking, "unlocking"),
        (Self::Ejecting, "ejecting"),
    ];

    /// The state with this value of the block property.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.iter().find(|(_, n)| *n == name).map(|s| s.0)
    }

    /// The value of the block property.
    #[must_use]
    pub fn name(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|s| s.0 == self)
            .map_or("inactive", |s| s.1)
    }
}

/// The `config` of a vault.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// What a key pays.
    pub loot_table: String,
    /// What it shows, if not `loot_table`.
    pub display_table: Option<String>,
    /// How near a player wakes it.
    pub activation_range: f64,
    /// How far a player may go before it sleeps.
    pub deactivation_range: f64,
    /// The key it takes; a vault without one takes none.
    pub key: Option<Item>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            loot_table: "minecraft:chests/trial_chambers/reward".into(),
            display_table: None,
            activation_range: 4.0,
            deactivation_range: 4.5,
            key: Some(Item::new("minecraft:trial_key")),
        }
    }
}

/// What a vault remembers, in vanilla's `server_data` and `shared_data`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Vault {
    /// The item it shows.
    pub display: Option<Item>,
    /// The players near it that it can still pay.
    pub connected: Vec<u128>,
    /// The players it paid, the first paid first.
    pub rewarded: Vec<u128>,
    /// The tick before which it keeps its state.
    pub resumes_at: u64,
    /// What it still has to throw out, the next one last.
    pub to_eject: Vec<Item>,
    /// How many items the last key paid.
    pub total: usize,
}
