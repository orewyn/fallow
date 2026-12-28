//! The chunks that every server of a run generates: a square of one dimension.

use anyhow::{Context, Result};

/// A dimension of vanilla.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Dimension {
    #[default]
    Overworld,
    Nether,
    End,
}

impl Dimension {
    /// The name that `--dimension` takes.
    fn name(self) -> &'static str {
        match self {
            Self::Overworld => "overworld",
            Self::Nether => "nether",
            Self::End => "end",
        }
    }

    /// The ID of the dimension, which is that of its dimension type too.
    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Overworld => "minecraft:overworld",
            Self::Nether => "minecraft:the_nether",
            Self::End => "minecraft:the_end",
        }
    }

    pub(super) fn parse(name: &str) -> Result<Self> {
        [Self::Overworld, Self::Nether, Self::End]
            .into_iter()
            .find(|dimension| dimension.name() == name)
            .with_context(|| format!("no dimension {name:?}: overworld, nether or end"))
    }
}

/// `size` by `size` chunks, from the chunk `from` in x and in z.
#[derive(Clone, Copy, Debug)]
pub(super) struct Square {
    pub(super) dimension: Dimension,
    pub(super) from: u32,
    pub(super) size: u32,
}

impl Square {
    /// The block in x and in z where its four quarters meet.
    pub(super) fn centre(self) -> u32 {
        self.from * 16 + self.size * 8
    }

    /// The blocks from the centre that end one block short of each side.
    pub(super) fn radius(self) -> u32 {
        self.size * 8 - 1
    }

    pub(super) fn chunks(self) -> u64 {
        u64::from(self.size) * u64::from(self.size)
    }

    /// The part of the names of the results files that says which square it is. The
    /// square of the overworld at the origin has its size alone.
    pub(super) fn name(self) -> String {
        let Self {
            dimension,
            from,
            size,
        } = self;
        let dimension = match dimension {
            Dimension::Overworld => String::new(),
            other => format!("{}-", other.name()),
        };
        let from = match from {
            0 => String::new(),
            chunk => format!("-from{chunk}"),
        };
        format!("{dimension}{size}x{size}{from}")
    }
}

#[cfg(test)]
mod tests {
    use super::{Dimension, Square};

    #[test]
    fn the_overworld_at_the_origin_keeps_the_names_of_earlier_runs() {
        let mut square = Square {
            dimension: Dimension::Overworld,
            from: 0,
            size: 32,
        };
        assert_eq!(square.name(), "32x32");
        assert_eq!((square.centre(), square.radius()), (256, 255));
        square.dimension = Dimension::End;
        square.from = 128;
        assert_eq!(square.name(), "end-32x32-from128");
        assert_eq!(square.centre(), 2304);
    }
}
