//! Beehives and bee nests, as in vanilla: bees go in and wait, come out with their honey by
//! day and in dry weather, and a full hive gives combs to shears and honey to a bottle.
//!
//! The bees are only in the `bees` of the block entity, so a world that Orewyn or vanilla saved
//! keeps them. Orewyn moves them in and out ([`Ctx::take_into_hive`](orewyn::Ctx)), and still
//! lets the bees of a broken hive out.
//!
//! `ponytail:` the time inside is counted once a second, so a bee comes out up to a second late.
//! Smoke, fire, anger and stinging are not here yet, as in Orewyn before. Upgrade path:
//! Fallow#276.

mod ground;
mod harvest;
mod keeper;
mod rules;
pub(crate) use ground::write as write_entity;

pub use harvest::{Dispensed, harvest, harvest_from_dispenser};
pub use keeper::Hives;
pub use rules::{
    Bee, FULL, Hive, ROOM, WITH_NECTAR, WITHOUT_NECTAR, advance, bees, door, honey_after, stays_in,
};
