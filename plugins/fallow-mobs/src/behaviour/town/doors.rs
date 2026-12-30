//! Opening the wooden door in the way, and closing it behind, as vanilla does.

use alloc::vec::Vec;
use orewyn::chunks::{BlockPos, Vec3};

use orewyn::chunks::mobs::MobWorld;

/// How far ahead of its feet it finds a door in its way.
const AHEAD: f64 = 0.8;
/// The square of how far from a door it is when it closes it.
const BEHIND: f64 = 2.6;

/// A block of a door that a mob opens or closes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoorMove {
    /// One half of the door.
    pub at: BlockPos,
    /// Whether it opens.
    pub open: bool,
}

/// The door that a mob holds open.
#[derive(Debug, Default)]
pub(super) struct Doors {
    open: Vec<BlockPos>,
    moves: Vec<DoorMove>,
}

impl Doors {
    pub(super) fn take(&mut self) -> impl Iterator<Item = DoorMove> {
        core::mem::take(&mut self.moves).into_iter()
    }

    fn close(&mut self) {
        let shut = self.open.drain(..).map(|at| DoorMove { at, open: false });
        self.moves.extend(shut);
    }

    /// One tick of a mob at `feet` that walks towards `yaw`, or stands with `None`.
    pub(super) fn pass(&mut self, feet: Vec3, yaw: Option<f32>, world: &dyn MobWorld) {
        let far = |BlockPos { x, z, .. }: &BlockPos| {
            let (dx, dz) = (f64::from(*x) + 0.5 - feet.x, f64::from(*z) + 0.5 - feet.z);
            dx * dx + dz * dz > BEHIND
        };
        if self.open.first().is_some_and(far) {
            self.close();
        }
        let Some(turn) = yaw.map(|yaw| f64::from(yaw).to_radians()) else {
            return;
        };
        let ahead = Vec3::new(
            feet.x - libm::sin(turn) * AHEAD,
            feet.y,
            feet.z + libm::cos(turn) * AHEAD,
        );
        let door = orewyn::mobs::block_of(ahead);
        if !world.wooden_door(door) {
            return;
        }
        self.close();
        // Its own block and the other half.
        let halves = [door.y, door.y + 1, door.y - 1].map(|y| BlockPos { y, ..door });
        self.open = halves
            .into_iter()
            .filter(|&at| world.wooden_door(at))
            .take(2)
            .collect();
        let opened = self.open.iter().map(|&at| DoorMove { at, open: true });
        self.moves.extend(opened);
    }
}
