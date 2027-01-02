//! What sets a mob that goes for players on sight apart from an animal.

use orewyn::chunks::mobs::Monster;

use super::{Gives, Volley};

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
    /// One that hovers over its target and shoots at it in volleys.
    pub volley: Option<&'static Volley>,
}
