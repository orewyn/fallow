//! Block boxes and directions, as vanilla computes them.

/// A block position.
pub type Pos = [i32; 3];

pub use super::turn::{Mirror, Rotation};
pub use crate::features::Dir as Direction;

/// An inclusive box of blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BBox {
    /// The lowest corner.
    pub min: Pos,
    /// The highest corner.
    pub max: Pos,
}

impl BBox {
    /// The box spanned by two corners.
    #[must_use]
    pub fn from_corners(a: Pos, b: Pos) -> Self {
        Self {
            min: [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
            max: [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
        }
    }

    /// A box of `size` seen from `foot` facing `facing`, shifted by
    /// `offset` in the piece's local axes.
    #[must_use]
    pub fn oriented(foot: Pos, [ox, oy, oz]: Pos, [w, h, d]: Pos, facing: Direction) -> Self {
        let [x, y, z] = foot;
        let (xs, zs) = match facing {
            Direction::North => ((ox, w - 1 + ox), (1 - d + oz, oz)),
            Direction::West => ((1 - d + oz, oz), (ox, w - 1 + ox)),
            Direction::East => ((oz, d - 1 + oz), (ox, w - 1 + ox)),
            _ => ((ox, w - 1 + ox), (oz, d - 1 + oz)),
        };
        Self {
            min: [x + xs.0, y + oy, z + zs.0],
            max: [x + xs.1, y + h - 1 + oy, z + zs.1],
        }
    }

    /// Moves the box.
    #[must_use]
    pub fn moved(self, d: Pos) -> Self {
        Self {
            min: add(self.min, d),
            max: add(self.max, d),
        }
    }

    /// The box with the two corners, in any order.
    #[must_use]
    pub fn around(a: Pos, b: Pos) -> Self {
        Self::from_corners(a, b)
    }

    /// The smallest box that holds both.
    #[must_use]
    pub fn union(self, o: Self) -> Self {
        Self {
            min: [0, 1, 2].map(|a| self.min[a].min(o.min[a])),
            max: [0, 1, 2].map(|a| self.max[a].max(o.max[a])),
        }
    }

    /// The box grown by `by` blocks on every side.
    #[must_use]
    pub fn inflated(self, by: i32) -> Self {
        Self {
            min: self.min.map(|v| v - by),
            max: self.max.map(|v| v + by),
        }
    }

    /// Whether the position is inside.
    #[must_use]
    pub fn contains(&self, p: Pos) -> bool {
        (0..3).all(|a| p[a] >= self.min[a] && p[a] <= self.max[a])
    }

    /// Whether the two boxes share a block.
    #[must_use]
    pub fn intersects(&self, o: &Self) -> bool {
        (0..3).all(|a| self.max[a] >= o.min[a] && self.min[a] <= o.max[a])
    }

    /// Whether `o` lies wholly inside.
    #[must_use]
    pub fn encloses(&self, o: &Self) -> bool {
        (0..3).all(|a| o.min[a] >= self.min[a] && o.max[a] <= self.max[a])
    }

    /// Whether the box meets the columns of chunk `(cx, cz)`, grown by `margin` blocks.
    #[must_use]
    pub fn meets_chunk(&self, cx: i32, cz: i32, margin: i32) -> bool {
        let (x, z) = (cx * 16, cz * 16);
        self.max[0] >= x - margin
            && self.min[0] <= x + 15 + margin
            && self.max[2] >= z - margin
            && self.min[2] <= z + 15 + margin
    }

    /// The number of blocks along Y.
    #[must_use]
    pub fn y_span(&self) -> i32 {
        self.max[1] - self.min[1] + 1
    }
}

/// The sum of two positions.
#[must_use]
pub fn add(a: Pos, b: Pos) -> Pos {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// The difference of two positions.
#[must_use]
pub fn sub(a: Pos, b: Pos) -> Pos {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
