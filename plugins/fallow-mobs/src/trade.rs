//! The trade of villagers: the offers that a villager keeps in its saved data, the ones that
//! it draws from the data of the game, and what a trade gives it.
//!
//! The offers stay in vanilla's keys (`VillagerData`, `Xp` and `Offers`), so vanilla and
//! Orewyn read a world that a plugin traded in. Nothing here calls the instance, so any
//! plugin can use these rules on any entity.

mod book;
mod merchant;
mod offer;
#[cfg(test)]
mod tests;

pub use book::draw;
pub use merchant::{Merchant, Taken};
pub use offer::Offer;
