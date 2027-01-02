//! Which sensor each listener of the plugin belongs to.

use alloc::collections::BTreeMap;

use orewyn::prelude::*;

/// A sensor: its world and its position.
pub(crate) type Place = (WorldHandle, [i32; 3]);

/// The numbers of the listeners, both ways.
#[derive(Default)]
pub(crate) struct Ears {
    numbers: BTreeMap<Place, u32>,
    places: BTreeMap<u32, Place>,
}

impl Ears {
    pub(crate) fn listens(&self, place: Place) -> bool {
        self.numbers.contains_key(&place)
    }

    /// The lowest number that no sensor has. The listeners outlive a reload of the plugin, so
    /// one that starts over replaces the old ones.
    pub(crate) fn free(&self) -> u32 {
        (1..)
            .zip(self.places.keys())
            .find(|&(expected, &number)| expected != number)
            .map_or_else(
                || u32::try_from(self.places.len()).map_or(u32::MAX, |n| n.saturating_add(1)),
                |(expected, _)| expected,
            )
    }

    pub(crate) fn add(&mut self, place: Place, number: u32) {
        self.numbers.insert(place, number);
        self.places.insert(number, place);
    }

    pub(crate) fn place(&self, number: u32) -> Option<Place> {
        self.places.get(&number).copied()
    }

    /// Forgets the sensors that `gone` picks and returns their numbers.
    pub(crate) fn take(&mut self, gone: impl Fn(Place) -> bool) -> Vec<u32> {
        let taken: Vec<(Place, u32)> = self
            .numbers
            .iter()
            .filter(|&(&place, _)| gone(place))
            .map(|(&place, &number)| (place, number))
            .collect();
        taken.into_iter().map(|t| self.forget(t)).collect()
    }

    /// Forgets the sensor at `place` and returns its number.
    pub(crate) fn remove(&mut self, place: Place) -> Option<u32> {
        let number = self.numbers.get(&place).copied()?;
        Some(self.forget((place, number)))
    }

    fn forget(&mut self, (place, number): (Place, u32)) -> u32 {
        self.numbers.remove(&place);
        self.places.remove(&number);
        number
    }
}
