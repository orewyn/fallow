//! What beacons and conduits give, and to whom, as in vanilla. The pyramid, the beam, the
//! water and the frame are Orewyn's: it tells the layers and the frame blocks.

use alloc::vec::Vec;

use orewyn::blocks::{Beacon, Gift, Nearby};
use orewyn::prelude::BlockPos;

/// The layers of a full pyramid.
const FULL: u8 = 4;
/// Half the width of a player, and its height.
const HALF: f64 = 0.3;
const HEIGHT: f64 = 1.8;
/// The ticks of Conduit Power after a player leaves.
const CONDUIT_TICKS: i32 = 260;

/// One effect that a beacon gives: its name, the level minus one and the ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Power<'a> {
    /// The effect, such as `speed`.
    pub effect: &'a str,
    /// The level minus one.
    pub amplifier: u8,
    /// The ticks that it lasts.
    pub duration: i32,
}

/// The effects that a beacon gives each time. A full pyramid doubles the first power when the
/// second is the same, and else adds the second.
///
/// ```
/// use fallow_crafting::beacon_powers;
/// use orewyn::blocks::Beacon;
///
/// let beacon = Beacon {
///     layers: 4,
///     primary: Some("speed".into()),
///     secondary: Some("speed".into()),
/// };
/// let powers = beacon_powers(&beacon);
/// assert_eq!(powers.len(), 1);
/// assert_eq!((powers[0].amplifier, powers[0].duration), (1, 340));
/// ```
#[must_use]
pub fn beacon_powers(beacon: &Beacon) -> Vec<Power<'_>> {
    let Some(first) = beacon.primary.as_deref().filter(|_| beacon.layers > 0) else {
        return Vec::new();
    };
    let duration = (9 + i32::from(beacon.layers) * 2) * 20;
    let full = beacon.layers >= FULL;
    let second = beacon.secondary.as_deref().filter(|_| full);
    let doubled = second == Some(first);
    let power = |effect, amplifier| Power {
        effect,
        amplifier,
        duration,
    };
    let mut powers = alloc::vec![power(first, u8::from(doubled))];
    powers.extend(second.filter(|_| !doubled).map(|second| power(second, 0)));
    powers
}

/// Whether a beacon at `at` with `layers` of pyramid reaches a player whose feet are at
/// `feet`: ten blocks for each layer and ten more to each side and down, and any height up.
#[must_use]
pub fn beacon_reaches(at: BlockPos, layers: u8, [x, y, z]: [f64; 3]) -> bool {
    let range = f64::from(layers) * 10.0 + 10.0;
    let beside = |feet: f64, block: i32| {
        let block = f64::from(block);
        feet - HALF < block + 1.0 + range && feet + HALF > block - range
    };
    beside(x, at.x) && beside(z, at.z) && y + HEIGHT > f64::from(at.y) - range
}

/// What a beacon at `at` gives the players near it, as a `#[orewyn::beacon]` handler
/// answers it.
#[must_use]
pub fn beacon_gifts(at: BlockPos, beacon: &Beacon, near: &[Nearby]) -> Vec<Gift> {
    let powers = beacon_powers(beacon);
    near.iter()
        .filter(|n| beacon_reaches(at, beacon.layers, n.feet.into()))
        .flat_map(|n| {
            let gift = |p: &Power<'_>| Gift::new(n.player, p.effect, p.amplifier, p.duration);
            powers.iter().map(gift)
        })
        .collect()
}

/// Whether a conduit at `at` with `frame` blocks reaches the block of a player whose feet are
/// at `feet`: 16 blocks for each 7 frame blocks.
///
/// ```
/// use fallow_crafting::conduit_reaches;
/// use orewyn::prelude::BlockPos;
///
/// let at = BlockPos::new(0, 0, 0);
/// assert!(conduit_reaches(at, 16, [31.9, 0.0, 0.0]));
/// assert!(!conduit_reaches(at, 16, [32.0, 0.0, 0.0]));
/// ```
#[must_use]
pub fn conduit_reaches(at: BlockPos, frame: u8, feet: [f64; 3]) -> bool {
    let range = f64::from(i32::from(frame / 7) * 16);
    let away: f64 = feet
        .iter()
        .zip([at.x, at.y, at.z])
        .map(|(&feet, block)| {
            let apart = libm::floor(feet) - f64::from(block);
            apart * apart
        })
        .sum();
    away < range * range
}

/// What a conduit at `at` gives: Conduit Power to the players in water or rain that it
/// reaches, as a `#[orewyn::conduit]` handler answers it.
#[must_use]
pub fn conduit_gifts(at: BlockPos, frame: u8, near: &[Nearby]) -> Vec<Gift> {
    near.iter()
        .filter(|n| n.wet && conduit_reaches(at, frame, n.feet.into()))
        .map(|n| Gift::new(n.player, "conduit_power", 0, CONDUIT_TICKS))
        .collect()
}
