//! Walking to a berry bush. The plugin picks the berries of one that the mob stands at.

use orewyn::chunks::{BlockPos, Vec3};
use orewyn::mobs::goals::{Flag, Flags, Goal};

use super::super::{Body, Wanted};

/// The blocks to the sides within which it is at a bush.
const AT: f64 = 1.2;
/// The goal ticks that it leaves bushes alone once it was at one.
const FULL: u32 = 100;

#[derive(Default)]
pub(in crate::behaviour) struct Browse {
    rest: u32,
}

fn middle(BlockPos { x, y, z }: BlockPos) -> Vec3 {
    [f64::from(x) + 0.5, f64::from(y), f64::from(z) + 0.5].into()
}

impl Goal<Body> for Browse {
    fn flags(&self) -> Flags {
        Flags::of(&[Flag::Move])
    }

    fn can_use(&mut self, body: &mut Body) -> bool {
        self.rest = self.rest.saturating_sub(1);
        self.rest == 0 && body.woods.bush.is_some()
    }

    fn can_continue(&mut self, body: &mut Body) -> bool {
        self.rest == 0 && body.woods.bush.is_some()
    }

    fn tick(&mut self, body: &mut Body) {
        let Some(bush) = body.woods.bush.map(middle) else {
            return;
        };
        let near = (bush.x - body.feet.x).abs() <= AT && (bush.z - body.feet.z).abs() <= AT;
        if near {
            self.rest = FULL;
        }
        body.wanted = Some(Wanted::Follow(bush, 1.0));
    }

    fn stop(&mut self, body: &mut Body) {
        body.wanted = Some(Wanted::Stay);
    }
}
