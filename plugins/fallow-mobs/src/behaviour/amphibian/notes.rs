//! What the mind of an amphibian and its plugin share.

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// What a mind and the plugin that runs it tell each other.
#[derive(Debug, Default)]
pub struct Notes {
    /// The mind saw water where the mob is.
    pub(super) wet: AtomicBool,
    /// The ticks for which it still plays dead.
    pub(super) dead: AtomicU32,
}

impl Notes {
    /// Whether the mob was in water at its last tick.
    #[must_use]
    pub fn wet(&self) -> bool {
        self.wet.load(Ordering::Relaxed)
    }

    /// Whether it plays dead.
    #[must_use]
    pub fn playing_dead(&self) -> bool {
        self.dead.load(Ordering::Relaxed) > 0
    }

    /// Makes it play dead for `ticks`, if it is still in water.
    pub fn play_dead(&self, ticks: u32) {
        self.dead.store(ticks, Ordering::Relaxed);
    }
}
