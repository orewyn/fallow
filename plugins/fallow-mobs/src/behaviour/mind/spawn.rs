//! A new animal: its numbers and the goals that it starts with.

use orewyn::chunks::ticks::TickRandom;

use super::super::anger::Jaws;
use super::super::collar::Collar;
use super::super::curl::Curling;
use super::super::goal_set;
use super::super::grudge::Grudge;
use super::super::guard::Watch;
use super::super::head::Head;
use super::super::hop::Hop;
use super::super::lay::Lay;
use super::super::{Animal, Body};
use super::Mind;

impl Mind {
    /// The mind of a new `animal`.
    #[must_use]
    pub fn new(animal: Animal, seed: u64) -> Self {
        let mut random = TickRandom::new(&[seed]);
        let lay = animal.lays.then(|| Lay::new(&mut random));
        Self {
            grazes: animal.grazes,
            speed: animal.speed,
            flight: animal.flight,
            goals: goal_set::of(&animal),
            body: Body::new(random),
            path: None,
            lay,
            curling: animal.curls.then(Curling::default),
            hop: animal.hare.map(|_| Hop::default()),
            head: Head::default(),
            collar: animal
                .tamed_by
                .is_some_and(|t| t.collar)
                .then(Collar::default),
            jaws: Jaws::new(animal.guards.is_some_and(|g| g.rears)),
            grudge: animal.fights.map(|_| Grudge::default()),
            guard: animal.guards.map(Watch::new),
            standing: None,
            age: 0,
            spread: u32::from(seed.is_multiple_of(2)),
        }
    }
}
