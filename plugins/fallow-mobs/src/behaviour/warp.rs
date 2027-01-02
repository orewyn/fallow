//! Where one that teleports may go, as vanilla's `Enderman.teleport` picks a spot and
//! `LivingEntity.randomTeleport` finds the ground below it. Who asks reads the blocks.

use orewyn::chunks::Vec3;
use orewyn::chunks::ticks::TickRandom;

/// How far a random teleport goes to each side, and half of how far up or down.
const REACH: f64 = 32.0;
const RISE: u32 = 64;

/// What a block of the column below a spot is to one that teleports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    /// Nothing to stand on or to bump into.
    Open,
    /// Water or lava.
    Liquid,
    /// A block that holds whoever lands on it.
    Ground,
    /// A block to stand on that vanilla never teleports onto.
    Shunned,
}

fn unit(random: &mut TickRandom) -> f64 {
    f64::from(random.next_below(1 << 24)) / f64::from(1_u32 << 24)
}

/// A spot somewhere around `from`.
#[must_use]
pub fn random_spot(from: Vec3, random: &mut TickRandom) -> Vec3 {
    let x = from.x + (unit(random) - 0.5) * REACH * 2.0;
    let y = from.y + f64::from(random.next_below(RISE)) - f64::from(RISE / 2);
    let z = from.z + (unit(random) - 0.5) * REACH * 2.0;
    Vec3::new(x, y, z)
}

/// A spot some 16 blocks from `from` towards `eye`.
#[must_use]
pub fn toward_spot(from: Vec3, eye: Vec3, random: &mut TickRandom) -> Vec3 {
    let off = [from.x - eye.x, from.y - eye.y, from.z - eye.z];
    let long = libm::sqrt(off.iter().map(|v| v * v).sum::<f64>()).max(0.001);
    let [dx, dy, dz] = off.map(|v| v / long * 16.0);
    let x = from.x + (unit(random) - 0.5) * 8.0 - dx;
    let y = from.y + f64::from(random.next_below(16)) - 8.0 - dy;
    let z = from.z + (unit(random) - 0.5) * 8.0 - dz;
    Vec3::new(x, y, z)
}

/// Where in `column` one `tall` blocks high lands. The column goes down from the top: its first
/// `tall` cells are above the spot's block. The answer is the index of the cell of its feet,
/// or `None` when it finds no ground, or only a shunned one, or no room above it.
#[must_use]
pub fn landing(column: &[Cell], tall: usize) -> Option<usize> {
    let from = tall + 1;
    let ground =
        (from..column.len()).find(|&i| matches!(column[i], Cell::Ground | Cell::Shunned))?;
    let room = column.get(ground - tall..ground)?;
    (column[ground] == Cell::Ground && room.iter().all(|&c| c == Cell::Open)).then(|| ground - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Cell::{Ground, Liquid, Open, Shunned};

    #[test]
    fn one_lands_on_the_first_ground_below_with_room_above() {
        assert_eq!(landing(&[Open, Open, Open, Open, Open, Ground], 3), Some(4));
        assert_eq!(landing(&[Open, Open, Open, Open, Open, Open], 3), None);
        assert_eq!(
            landing(&[Open, Liquid, Open, Open, Open, Ground], 3),
            Some(4)
        );
        assert_eq!(landing(&[Open, Open, Open, Liquid, Open, Ground], 3), None);
        assert_eq!(landing(&[Open, Open, Open, Open, Open, Shunned], 3), None);
    }

    #[test]
    fn a_spot_toward_someone_is_nearer_to_them() {
        let mut random = TickRandom::new(&[1]);
        let eye = Vec3::new(40.0, 0.0, 0.0);
        let spot = toward_spot(Vec3::new(0.0, 0.0, 0.0), eye, &mut random);
        assert!(spot.x > 10.0 && spot.x < 22.0, "{spot:?}");
    }
}
