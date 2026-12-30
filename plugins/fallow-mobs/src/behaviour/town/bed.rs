//! The bed of a townsfolk, and where it lies in it.
use orewyn::chunks::{BlockPos, Vec3};

/// How far above the floor of its bed block a sleeper lies.
const MATTRESS: f64 = 0.6875;
/// How far from the middle of the head, towards the foot, a sleeper's position is: the
/// client draws its body from there towards the head.
const BODY: f64 = 1.4;
/// The bed that a mob sleeps in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bed {
    /// The head of the bed.
    pub head: BlockPos,
    /// From the foot to the head, on x and z.
    pub facing: [i8; 2],
    /// Nobody else lies in it.
    pub free: bool,
}

impl Bed {
    /// Where the sleeper's feet go, and the way its body faces so that it lies along the bed.
    pub(super) fn lying(self) -> (Vec3, f32) {
        let BlockPos { x, y, z } = self.head;
        let [dx, dz] = self.facing.map(f64::from);
        let at = Vec3::new(
            f64::from(x) + 0.5 - dx * BODY,
            f64::from(y) + MATTRESS,
            f64::from(z) + 0.5 - dz * BODY,
        );
        let yaw = match self.facing {
            [0, 1] => 90.0,
            [0, -1] => 270.0,
            [1, _] => 180.0,
            _ => 0.0,
        };
        (at, yaw)
    }
}
