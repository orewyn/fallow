//! Opening the wooden door in the way, and closing it behind, as vanilla does.

use alloc::vec::Vec;

use orewyn::chunks::mobs::MobWorld;

/// How far ahead of its feet it finds a door in its way.
const AHEAD: f64 = 0.8;
/// The square of how far from a door it is when it closes it.
const BEHIND: f64 = 2.6;

/// A block of a door that a mob opens or closes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoorMove {
    /// One half of the door.
    pub at: [i32; 3],
    /// Whether it opens.
    pub open: bool,
}

/// The door that a mob holds open.
#[derive(Debug, Default)]
pub(super) struct Doors {
    open: Vec<[i32; 3]>,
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
    pub(super) fn pass(&mut self, feet: [f64; 3], yaw: Option<f32>, world: &dyn MobWorld) {
        let far = |[x, _, z]: &[i32; 3]| {
            let (dx, dz) = (f64::from(*x) + 0.5 - feet[0], f64::from(*z) + 0.5 - feet[2]);
            dx * dx + dz * dz > BEHIND
        };
        if self.open.first().is_some_and(far) {
            self.close();
        }
        let Some(turn) = yaw.map(|yaw| f64::from(yaw).to_radians()) else {
            return;
        };
        let ahead = [
            feet[0] - libm::sin(turn) * AHEAD,
            feet[1],
            feet[2] + libm::cos(turn) * AHEAD,
        ];
        let [x, y, z] = <[i32; 3]>::from(orewyn::mobs::block_of(ahead));
        if !world.wooden_door([x, y, z]) {
            return;
        }
        self.close();
        // Its own block and the other half.
        let halves = [y, y + 1, y - 1].map(|y| [x, y, z]);
        self.open = halves
            .into_iter()
            .filter(|&at| world.wooden_door(at))
            .take(2)
            .collect();
        let opened = self.open.iter().map(|&at| DoorMove { at, open: true });
        self.moves.extend(opened);
    }
}
