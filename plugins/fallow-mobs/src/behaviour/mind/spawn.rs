//! A new animal: its numbers and the goals that it starts with.

use orewyn::chunks::ticks::TickRandom;

use super::super::anger::Jaws;
use super::super::breach::Breach;
use super::super::collar::Collar;
use super::super::curl::Curling;
use super::super::goal_set;
use super::super::grudge::Grudge;
use super::super::guard::Watch;
use super::super::head::Head;
use super::super::hop::Hop;
use super::super::hunt::Hunt;
use super::super::lay::Lay;
use super::super::swell::Charge;
use super::super::volley::Barrage;
use super::super::way::FOLLOW_RANGE;
use super::super::{Animal, Body};
use super::Mind;
use crate::foods::Foods;

impl Mind {
    /// The mind of a new `animal`. `foods` says what the tags that it follows hold.
    #[must_use]
    pub fn new(animal: Animal, seed: u64, foods: &Foods) -> Self {
        let mut random = TickRandom::new(&[seed]);
        let lay = animal.lays.then(|| Lay::new(&mut random));
        let hostile = animal.hostile;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a follow range is a few blocks"
        )]
        let follow_range = hostile.map_or(FOLLOW_RANGE, |h| h.monster.follow_range as f32);
        Self {
            grazes: animal.grazes,
            speed: animal.speed,
            flight: animal.flight,
            goals: goal_set::of(&animal, foods.items(animal.food)),
            body: Body::new(random),
            path: None,
            lay,
            wild: animal.wild,
            curling: animal.curls.then(Curling::default),
            hop: animal.hare.map(|_| Hop::default()),
            head: Head::default(),
            collar: animal
                .tamed_by
                .is_some_and(|t| t.collar)
                .then(Collar::default),
            jaws: Jaws::new(animal.guards.is_some_and(|g| g.rears)),
            // One that hunts forgets who it cannot see, and not after a while.
            grudge: (animal.fights.filter(|_| hostile.is_none())).map(|_| Grudge::default()),
            hunt: hostile.map(|_| Hunt::default()),
            charge: hostile.and_then(|h| h.swells).map(|_| Charge::default()),
            barrage: hostile.and_then(|h| h.volley).map(Barrage::new),
            breach: Breach::default(),
            follow_range,
            baby_speed: hostile.map_or(1.0, |h| h.baby_speed),
            guard: animal.guards.map(Watch::new),
            standing: None,
            dozing: false,
            age: 0,
            spread: u32::from(seed.is_multiple_of(2)),
        }
    }
}
