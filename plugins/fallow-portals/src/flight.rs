//! The flight of a thrown eye of ender, as vanilla 26.4.1 steers it (`EyeOfEnder`).

use orewyn::prelude::*;

/// Vanilla ends the flight when the age passes this many ticks.
const LIFE: u32 = 80;
/// A target farther than this on the ground is flown at only this far.
const REACH: f64 = 12.0;
/// How high above its start an eye aims at when the target is far.
const CLIMB: f64 = 8.0;

/// One eye on its way.
pub(crate) struct Flight {
    pub(crate) at: Vec3,
    velocity: Vec3,
    target: Vec3,
    age: u32,
}

impl Flight {
    /// An eye at `from` that was told of a stronghold at `toward`.
    pub(crate) fn new(from: Vec3, toward: Vec3) -> Self {
        let (dx, dz) = (toward.x - from.x, toward.z - from.z);
        let far = libm::hypot(dx, dz);
        let target = if far > REACH {
            let step = REACH / far;
            Vec3::new(from.x + dx * step, from.y + CLIMB, from.z + dz * step)
        } else {
            toward
        };
        Self {
            at: from,
            velocity: Vec3::default(),
            target,
            age: 0,
        }
    }

    /// One tick. Returns whether the eye flies on.
    pub(crate) fn tick(&mut self) -> bool {
        let next = self.at + self.velocity;
        self.velocity = steer(self.velocity, next, self.target);
        self.at = next;
        self.age += 1;
        self.age <= LIFE
    }
}

fn steer(velocity: Vec3, at: Vec3, target: Vec3) -> Vec3 {
    let (dx, dz) = (target.x - at.x, target.z - at.z);
    let left = libm::hypot(dx, dz);
    let flat = libm::hypot(velocity.x, velocity.z);
    let mut speed = flat + 0.0025 * (left - flat);
    let mut rise = velocity.y;
    if left < 1.0 {
        speed *= 0.8;
        rise *= 0.8;
    }
    let toward = if at.y - velocity.y < target.y {
        1.0
    } else {
        -1.0
    };
    let scale = if left > 0.0 { speed / left } else { 0.0 };
    Vec3::new(dx * scale, rise + (toward - rise) * 0.015, dz * scale)
}

/// Whether the eye of this draw drops as an item at its end, and does not shatter.
pub(crate) fn survives(random: &mut Random) -> bool {
    random.below(5) > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fly(mut eye: Flight) -> (u32, Vec3) {
        let mut ticks = 1;
        while eye.tick() {
            ticks += 1;
        }
        (ticks, eye.at)
    }

    #[test]
    fn a_far_target_is_flown_at_for_twelve_blocks_and_from_below() {
        let (ticks, end) = fly(Flight::new(
            Vec3::new(0.0, 64.0, 0.0),
            Vec3::new(3000.0, 0.0, 4000.0),
        ));
        assert_eq!(ticks, 81);
        assert!(end.y > 68.0 && end.y < 76.0, "{end:?}");
        let flown = libm::hypot(end.x, end.z);
        assert!(flown > 4.0 && flown < 14.0, "{flown}");
        assert!((end.x * 4.0 - end.z * 3.0).abs() < 1e-6, "{end:?}");
    }

    #[test]
    fn a_near_target_is_flown_down_to() {
        let (_, end) = fly(Flight::new(
            Vec3::new(0.0, 64.0, 0.0),
            Vec3::new(5.0, 0.0, 0.0),
        ));
        assert!(end.y < 64.0 && end.x > 0.0, "{end:?}");
    }

    #[test]
    fn four_eyes_in_five_drop() {
        let dropped = (0..10_000)
            .filter(|id| survives(&mut Random::seeded(1, *id, 0)))
            .count();
        assert!((7800..8200).contains(&dropped), "{dropped}");
    }
}
