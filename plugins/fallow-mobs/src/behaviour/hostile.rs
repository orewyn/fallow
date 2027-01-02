//! What sets a mob that goes for players on sight apart from an animal.

use orewyn::chunks::mobs::Monster;

use super::Gives;

/// One that goes for players on sight. It does not breed, panic or follow food.
#[derive(Debug, Clone, Copy)]
pub struct Hostile {
    /// What the instance keeps of it: its sight, armour, experience and whether it burns.
    pub monster: Monster,
    /// How much faster a baby of it is.
    pub baby_speed: f32,
    /// One that swells beside its target and explodes, with the speed modifier at which it
    /// runs from cats.
    pub swells: Option<f32>,
    /// What its bite gives.
    pub gives: Option<Gives>,
    /// It climbs the walls that stand between it and whom it goes for.
    pub climbs: bool,
    /// It leaps at whom it goes for from a few blocks away.
    pub leaps: bool,
    /// In light it starts no hunt of its own, and gives up the one it has now and then.
    pub calm_in_light: bool,
}
