//! A new animal: its numbers and the goals that it starts with.

use orewyn::chunks::ticks::TickRandom;

use super::super::anger::Jaws;
use super::super::antics::Antics;
use super::super::curl::Curling;
use super::super::goal_set::{self, Goals};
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
        let spawned = Self::with(goal_set::of(&animal), random, animal.speed, seed);
        Self {
            grazes: animal.grazes,
            flight: animal.flight,
            health: animal.health.unwrap_or_default(),
            grudge: animal.fights.map(|_| Grudge::default()),
            guard: animal.guards.map(Watch::new),
            jaws: Jaws::new(animal.guards.is_some_and(|g| g.rears)),
            lay,
            wild: animal.wild,
            antics: animal.idles.map(Antics::new),
            curling: animal.curls.then(Curling::default),
            hop: animal.hare.map(|_| Hop::default()),
            ..spawned
        }
    }

    fn with(goals: Goals, random: TickRandom, speed: f32, spread_by: u64) -> Self {
        Self {
            grazes: false,
            speed,
            health: 0.0,
            flight: None,
            goals,
            body: Body::new(random),
            path: None,
            lay: None,
            curling: None,
            hop: None,
            head: Head::default(),
            jaws: Jaws::default(),
            grudge: None,
            guard: None,
            standing: None,
            wild: None,
            antics: None,
            dozing: false,
            age: 0,
            spread: u32::from(spread_by.is_multiple_of(2)),
        }
    }
}
