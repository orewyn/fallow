//! Where the child of a fortress or stronghold piece stands.

use super::geom::{BBox, Direction, Pos};

/// A side of a piece that another piece is joined to.
#[derive(Clone, Copy)]
pub(super) enum Side {
    /// The child piece straight ahead, `(across, up)`.
    Forward(i32, i32),
    /// The child piece to the left, `(up, along)`.
    Left(i32, i32),
    /// The child piece to the right, `(up, along)`.
    Right(i32, i32),
}

/// Where the child of a piece stands, and which way it faces.
pub(super) struct Foot {
    pub(super) at: Pos,
    pub(super) facing: Direction,
}

pub(super) fn foot(parent: BBox, facing: Direction, side: Side) -> Foot {
    let [x0, y0, z0] = parent.min;
    let [x1, _, z1] = parent.max;
    let along_z = matches!(facing, Direction::North | Direction::South);
    let (at, facing) = match side {
        Side::Forward(x_off, y_off) => {
            let y = y0 + y_off;
            let at = match facing {
                Direction::North => [x0 + x_off, y, z0 - 1],
                Direction::South => [x0 + x_off, y, z1 + 1],
                Direction::West => [x0 - 1, y, z0 + x_off],
                _ => [x1 + 1, y, z0 + x_off],
            };
            (at, facing)
        }
        Side::Left(y_off, z_off) if along_z => ([x0 - 1, y0 + y_off, z0 + z_off], Direction::West),
        Side::Left(y_off, z_off) => ([x0 + z_off, y0 + y_off, z0 - 1], Direction::North),
        Side::Right(y_off, z_off) if along_z => ([x1 + 1, y0 + y_off, z0 + z_off], Direction::East),
        Side::Right(y_off, z_off) => ([x0 + z_off, y0 + y_off, z1 + 1], Direction::South),
    };
    Foot { at, facing }
}
