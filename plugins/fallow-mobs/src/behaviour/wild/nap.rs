//! Sleeping by day under a roof, while nothing frightens it.

use orewyn::mobs::goals::{Flag, Flags, Goal};

use super::super::{Body, Wanted};

pub(in crate::behaviour) struct Nap;

fn tired(body: &Body) -> bool {
    let woods = &body.woods;
    woods.day && woods.sheltered && woods.on_ground && woods.danger.is_none() && !body.hurt
}

impl Goal<Body> for Nap {
    fn flags(&self) -> Flags {
        Flags::of(&[Flag::Move, Flag::Look, Flag::Jump])
    }

    fn can_use(&mut self, body: &mut Body) -> bool {
        tired(body)
    }

    fn can_continue(&mut self, body: &mut Body) -> bool {
        tired(body)
    }

    fn start(&mut self, body: &mut Body) {
        body.woods.asleep = true;
        body.wanted = Some(Wanted::Stay);
        body.look = None;
    }

    fn stop(&mut self, body: &mut Body) {
        body.woods.asleep = false;
    }
}
