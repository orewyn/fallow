//! The goals that an animal has, each with its priority.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use orewyn::mobs::goals::{Goal, GoalSelector};

use super::anger::Attack;
use super::breed::Breed;
use super::dig::Dig;
use super::flee::Flee;
use super::follow_owner::FollowOwner;
use super::follow_parent::FollowParent;
use super::graze::Graze;
use super::home::Home;
use super::hostile::Hostile;
use super::hover::Hover;
use super::look;
use super::panic::Panic;
use super::pollinate::Pollinate;
use super::sit::Sit;
use super::swell::Swell;
use super::wild::browse::Browse;
use super::wild::fetch::Fetch;
use super::wild::nap::Nap;
use super::wild::pounce::Pounce;
use super::{Animal, Body, stroll::Stroll, tempt::Tempt};

/// The blocks within which a player frightens a rabbit, and a shy one.
const HARE_RANGE: f64 = 8.0;
const SHY_RANGE: f64 = 16.0;
/// The speed modifiers of a shy one that runs.
const SHY_SPEEDS: [f32; 2] = [0.8, 1.33];
/// The speed modifiers of a wild one that runs.
const WILD_SPEEDS: [f32; 2] = [1.4, 1.6];
/// The blocks within which a player draws the eyes of one that swells.
const SWELLER_LOOK: f64 = 8.0;

/// The goals of one animal.
pub(super) type Goals = GoalSelector<Body, dyn Goal<Body> + Send>;

/// The goals of a new `animal`, which follows the items `food`.
pub(super) fn of(animal: &Animal, food: Vec<String>) -> Goals {
    if let Some(hostile) = animal.hostile {
        return hunter(animal, hostile);
    }
    let mut goals = Goals::default();
    if let Some(fights) = animal.fights {
        let speed = fights.chase;
        goals.add_boxed(3, Box::new(Attack { speed }));
    }
    let breed = animal.hare.map_or(1.0, |h| h.breed);
    let tamed_only = animal.tamed_by.is_some_and(|t| t.breeds_tamed);
    goals.add_boxed(3, Box::new(Breed::new(breed, tamed_only)));
    let tempt = Tempt::new(food, animal.tempt);
    goals.add_boxed(4, Box::new(if animal.shy { tempt.wary() } else { tempt }));
    if animal.shy {
        goals.add_boxed(5, Box::new(Flee::new(SHY_RANGE, SHY_SPEEDS)));
    }
    if let Some(hare) = animal.hare {
        goals.add_boxed(5, Box::new(Flee::new(HARE_RANGE, [hare.flee; 2])));
    } else {
        goals.add_boxed(6, Box::new(FollowParent::new(animal.follow_parent)));
    }
    if let Some(wild) = animal.wild {
        goals.add_boxed(2, Box::new(Flee::from_danger(WILD_SPEEDS)));
        goals.add_boxed(2, Box::new(Nap));
        goals.add_boxed(4, Box::new(Fetch::new(wild.eats, 1.2)));
        goals.add_boxed(5, Box::new(Pounce::new(wild.damage)));
        goals.add_boxed(6, Box::new(Browse::default()));
    }
    if animal.digs {
        goals.add_boxed(6, Box::new(Dig::default()));
    }
    if animal.hive {
        goals.add_boxed(5, Box::new(Pollinate::default()));
        goals.add_boxed(5, Box::new(Home));
    }
    if animal.flight.is_some() {
        goals.add_boxed(8, Box::new(Hover));
    }
    if animal.perches {
        pet(&mut goals, animal);
        goals.add_boxed(9, Box::new(look::AtPlayer::new(look::RANGE)));
    } else if animal.flight.is_none() {
        walking(&mut goals, animal);
    }
    goals
}

/// The goals of one that can be a pet: it panics when hurt, sits on command and follows.
fn pet(goals: &mut Goals, animal: &Animal) {
    goals.add_boxed(1, Box::new(Panic::new(animal.panic)));
    goals.add_boxed(2, Box::new(Sit));
    let follows = animal.tamed_by.map(|t| t.follows);
    goals.add_boxed(5, Box::new(FollowOwner::new(follows)));
}

/// The goals of an animal that walks, and not of one that flies.
fn walking(goals: &mut Goals, animal: &Animal) {
    pet(goals, animal);
    if animal.grazes {
        goals.add_boxed(7, Box::new(Graze::default()));
    }
    goals.add_boxed(8, Box::new(Stroll::new(animal.stroll)));
    let range = animal.hare.map_or(look::RANGE, |h| h.look);
    goals.add_boxed(9, Box::new(look::AtPlayer::new(range)));
    // A rabbit does not look around at random.
    if animal.hare.is_none() {
        goals.add_boxed(10, Box::new(look::Around::default()));
    }
}

/// The goals of one that goes for players, as those of `Zombie` and `Creeper`.
fn hunter(animal: &Animal, hostile: &Hostile) -> Goals {
    let mut goals = Goals::default();
    let speed = animal.fights.map_or(1.0, |f| f.chase);
    let Some(flee) = hostile.swells else {
        goals.add_boxed(2, Box::new(Attack { speed }));
        goals.add_boxed(7, Box::new(Stroll::new(animal.stroll)));
        goals.add_boxed(8, Box::new(look::AtPlayer::new(look::RANGE)));
        goals.add_boxed(8, Box::new(look::Around::default()));
        return goals;
    };
    goals.add_boxed(2, Box::new(Swell));
    goals.add_boxed(3, Box::new(Flee::feared(flee)));
    goals.add_boxed(4, Box::new(Attack { speed }));
    goals.add_boxed(5, Box::new(Stroll::new(animal.stroll)));
    goals.add_boxed(6, Box::new(look::AtPlayer::new(SWELLER_LOOK)));
    goals.add_boxed(6, Box::new(look::Around::default()));
    goals
}
