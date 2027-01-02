//! Directions.

use crate::math::java;
use crate::random::RandomSource;

use crate::features::registry::Property;

/// A direction, in the order of vanilla: down, up, north, south, west, east.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    /// -Y.
    Down,
    /// +Y.
    Up,
    /// -Z.
    North,
    /// +Z.
    South,
    /// -X.
    West,
    /// +X.
    East,
}

impl Dir {
    /// The property of a block that holds its face in this direction.
    #[must_use]
    pub fn property(self) -> Property {
        match self {
            Dir::Down => Property::Down,
            Dir::Up => Property::Up,
            Dir::North => Property::North,
            Dir::South => Property::South,
            Dir::West => Property::West,
            Dir::East => Property::East,
        }
    }

    /// All directions, in vanilla's order.
    pub const ALL: [Dir; 6] = [
        Dir::Down,
        Dir::Up,
        Dir::North,
        Dir::South,
        Dir::West,
        Dir::East,
    ];
    /// The horizontal directions in vanilla's order: north, east, south, west.
    pub const HORIZONTAL: [Dir; 4] = [Dir::North, Dir::East, Dir::South, Dir::West];

    /// Reads a name such as `down`.
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|d| d.name() == s)
    }

    /// The unit step.
    #[must_use]
    pub fn step(self) -> [i32; 3] {
        match self {
            Self::Down => [0, -1, 0],
            Self::Up => [0, 1, 0],
            Self::North => [0, 0, -1],
            Self::South => [0, 0, 1],
            Self::West => [-1, 0, 0],
            Self::East => [1, 0, 0],
        }
    }

    /// Whether the direction is along X or Z.
    #[must_use]
    pub fn is_horizontal(self) -> bool {
        !matches!(self, Self::Down | Self::Up)
    }

    /// A random horizontal direction.
    pub fn random_horizontal<R: RandomSource>(random: &mut R) -> Self {
        Self::HORIZONTAL[java::index(random.next_int_bounded(4))]
    }

    /// The axis name of the direction, as `axis` property values spell it.
    #[must_use]
    pub fn axis(self) -> &'static str {
        match self {
            Self::Down | Self::Up => "y",
            Self::North | Self::South => "z",
            Self::West | Self::East => "x",
        }
    }

    /// The direction turned clockwise; a vertical direction stays as it is.
    #[must_use]
    pub fn clockwise(self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
            other => other,
        }
    }

    /// The opposite direction.
    #[must_use]
    pub fn opposite(self) -> Self {
        match self {
            Self::Down => Self::Up,
            Self::Up => Self::Down,
            Self::North => Self::South,
            Self::South => Self::North,
            Self::West => Self::East,
            Self::East => Self::West,
        }
    }

    /// The position one step away.
    #[must_use]
    pub fn from(self, p: [i32; 3]) -> [i32; 3] {
        let s = self.step();
        [p[0] + s[0], p[1] + s[1], p[2] + s[2]]
    }

    /// The name of the direction, as block properties use it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Down => "down",
            Self::Up => "up",
            Self::North => "north",
            Self::South => "south",
            Self::West => "west",
            Self::East => "east",
        }
    }
}
