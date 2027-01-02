//! The patterns of blocks that vanilla builds golems of. Nothing here asks the instance.

use alloc::vec::Vec;

/// A block position.
pub(crate) type Pos = [i32; 3];

/// What a block is to a pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    /// A carved pumpkin or a jack o'lantern.
    Head,
    Snow,
    Iron,
    /// A block of `#minecraft:copper`.
    Copper,
    Air,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Golem {
    Snow,
    Iron,
    Copper,
}

impl Golem {
    /// The rows from the top, where `^` is the head, `#` the body and `~` air.
    const fn rows(self) -> &'static [&'static str] {
        match self {
            Self::Snow => &["^", "#", "#"],
            Self::Iron => &["~^~", "###", "~#~"],
            Self::Copper => &["^", "#"],
        }
    }

    const fn body(self) -> Part {
        match self {
            Self::Snow => Part::Snow,
            Self::Iron => Part::Iron,
            Self::Copper => Part::Copper,
        }
    }

    /// The column and row of the block where the golem appears.
    const fn feet(self) -> [i32; 2] {
        match self {
            Self::Snow => [0, 2],
            Self::Iron => [1, 2],
            Self::Copper => [0, 0],
        }
    }
}

/// A golem whose pattern is complete.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Built {
    pub golem: Golem,
    /// The blocks of the pattern, without the air in it.
    pub blocks: Vec<Pos>,
    /// Where the golem appears.
    pub feet: Pos,
    /// Where a copper golem's chest comes to stand.
    pub chest: Option<Pos>,
}

/// The ways, as vectors: up first, so that an upright golem is found first.
const WAYS: [Pos; 6] = [
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, -1],
    [0, 0, 1],
    [-1, 0, 0],
    [1, 0, 0],
];

/// A pattern laid into the world: its top left block and the ways its columns and rows go.
#[derive(Clone, Copy)]
struct Laid {
    origin: Pos,
    right: Pos,
    up: Pos,
}

impl Laid {
    fn block(self, [x, y]: [i32; 2]) -> Pos {
        core::array::from_fn(|a| self.origin[a] + self.right[a] * x - self.up[a] * y)
    }
}

/// The blocks of a pattern: column, row and what belongs there.
fn cells(golem: Golem) -> impl Iterator<Item = ([i32; 2], char)> {
    (0..).zip(golem.rows()).flat_map(|(y, row)| {
        let columns = (0..).zip(row.chars());
        columns.map(move |(x, c)| ([x, y], c))
    })
}

/// Every way that a pattern with its head at `head` can lie.
fn laid(golem: Golem, head: Pos) -> impl Iterator<Item = Laid> {
    let heads = cells(golem).filter(|&(_, c)| c == '^');
    heads.flat_map(move |([hx, hy], _)| {
        WAYS.into_iter().flat_map(move |up| {
            let across = WAYS.into_iter();
            // At right angles to `up`.
            let across = across.filter(move |r| r.iter().zip(up).all(|(r, u)| *r * u == 0));
            across.map(move |right| Laid {
                origin: core::array::from_fn(|a| head[a] - right[a] * hx + up[a] * hy),
                right,
                up,
            })
        })
    })
}

/// The golem that the head at `head` completes, turned any way that vanilla finds it: a snow
/// golem before an iron one before a copper one. `part` says what is at a position.
pub(crate) fn find(head: Pos, mut part: impl FnMut(Pos) -> Part) -> Option<Built> {
    if part(head) != Part::Head {
        return None;
    }
    [Golem::Snow, Golem::Iron, Golem::Copper]
        .into_iter()
        .find_map(|golem| {
            let found = laid(golem, head).find(|laid| {
                cells(golem).all(|(cell, c)| {
                    let want = match c {
                        '^' => Part::Head,
                        '#' => golem.body(),
                        _ => Part::Air,
                    };
                    part(laid.block(cell)) == want
                })
            })?;
            let blocks = cells(golem).filter(|&(_, c)| c != '~');
            Some(Built {
                golem,
                blocks: blocks.map(|(cell, _)| found.block(cell)).collect(),
                feet: found.block(golem.feet()),
                chest: (golem == Golem::Copper).then(|| found.block([0, 1])),
            })
        })
}
