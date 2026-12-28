//! What the mind of a diver and the plugin that runs it tell each other.

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// A value that one side sets and the other takes or reads.
///
/// `ponytail:` two atomics, not a lock: a plugin runs on one thread. Upgrade path: a lock.
#[derive(Debug, Default)]
struct Slot {
    set: AtomicBool,
    high: AtomicU64,
    low: AtomicU64,
}

impl Slot {
    #[expect(clippy::cast_possible_truncation, reason = "the two halves")]
    fn put(&self, value: u128) {
        self.high.store((value >> 64) as u64, Ordering::Relaxed);
        self.low.store(value as u64, Ordering::Relaxed);
        self.set.store(true, Ordering::Relaxed);
    }

    fn get(&self) -> Option<u128> {
        let half = |from: &AtomicU64| u128::from(from.load(Ordering::Relaxed));
        let value = half(&self.high) << 64 | half(&self.low);
        self.set.load(Ordering::Relaxed).then_some(value)
    }

    fn take(&self) -> Option<u128> {
        let value = self.get();
        self.clear();
        value
    }

    fn clear(&self) {
        self.set.store(false, Ordering::Relaxed);
    }
}

/// The notes of one diver.
#[derive(Debug, Default)]
pub struct DiverNotes {
    /// The mind saw water where the mob is.
    wet: AtomicBool,
    /// A player fed it since the plugin last looked.
    fed: Slot,
    /// The player who swims beside it now.
    companion: Slot,
    /// The column that it leads to.
    goal: Slot,
}

impl DiverNotes {
    /// Whether the mob was in water at its last tick.
    #[must_use]
    pub fn wet(&self) -> bool {
        self.wet.load(Ordering::Relaxed)
    }

    pub(super) fn set_wet(&self, wet: bool) {
        self.wet.store(wet, Ordering::Relaxed);
    }

    /// The player who fed it, once for each feeding.
    pub fn take_fed(&self) -> Option<u128> {
        self.fed.take()
    }

    pub(super) fn feed(&self, player: u128) {
        self.fed.put(player);
    }

    /// The player who swims with it now, once for each time that the mind says so.
    pub fn take_companion(&self) -> Option<u128> {
        self.companion.take()
    }

    pub(super) fn accompany(&self, player: u128) {
        self.companion.put(player);
    }

    /// Makes it lead to the column of `x` and `z`.
    pub fn lead_to(&self, x: i32, z: i32) {
        let [x, z] = [x, z].map(|v| u64::from(v.cast_unsigned()));
        self.goal.put(u128::from(x << 32 | z));
    }

    /// The column that it leads to.
    #[must_use]
    #[expect(clippy::cast_possible_truncation, reason = "the two halves")]
    pub fn goal(&self) -> Option<[i32; 2]> {
        let value = self.goal.get()? as u64;
        Some([(value >> 32) as u32, value as u32].map(u32::cast_signed))
    }

    pub(super) fn arrive(&self) {
        self.goal.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_column_west_and_north_of_the_origin_comes_back_as_it_was() {
        let notes = DiverNotes::default();
        notes.lead_to(-30, -7);
        assert_eq!(notes.goal(), Some([-30, -7]));
        notes.arrive();
        assert_eq!(notes.goal(), None);
    }
}
