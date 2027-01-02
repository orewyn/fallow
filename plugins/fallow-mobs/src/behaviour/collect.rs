//! Walking to a loose item that it wants. What it does with the item is the plugin's to do.

use orewyn::mobs::goals::{Flag, Flags, Goal};

use super::{Body, Wanted};

pub(super) struct Collect {
    pub(super) speed: f32,
}

impl Goal<Body> for Collect {
    fn flags(&self) -> Flags {
        Flags::of(&[Flag::Move])
    }

    fn can_use(&mut self, body: &mut Body) -> bool {
        body.loot.is_some()
    }

    fn can_continue(&mut self, body: &mut Body) -> bool {
        body.loot.is_some()
    }

    fn tick(&mut self, body: &mut Body) {
        if let Some(at) = body.loot {
            body.wanted = Some(Wanted::Follow(at, self.speed));
        }
    }

    fn stop(&mut self, body: &mut Body) {
        body.wanted = Some(Wanted::Stay);
    }
}
