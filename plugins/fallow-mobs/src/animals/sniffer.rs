//! The sniffer, as `Sniffer` of vanilla 26.4.1.

use super::COW;
use crate::behaviour::Animal;

/// A sniffer. It digs up ancient seeds and lays an egg in place of a baby.
pub const SNIFFER: Animal = Animal {
    health: Some(14.0),
    speed: 0.1,
    tempt: 1.25,
    follow_parent: 1.25,
    feeds: &["minecraft:torchflower_seeds"],
    food: &["minecraft:torchflower_seeds"],
    digs: true,
    egg: Some("minecraft:sniffer_egg"),
    ..COW
};
