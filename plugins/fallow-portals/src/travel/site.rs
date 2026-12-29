//! Where a new portal goes and what it is built of, as vanilla builds it.

use alloc::vec::Vec;

/// How far from the ideal place a portal is built.
const REACH: i32 = 16;

/// What the search reads of the destination.
pub(super) trait Ground {
    /// Whether the block at a position gives way to a portal: replaceable and no fluid.
    fn replaceable(&mut self, at: [i32; 3]) -> bool;
    /// Whether a portal can stand on the block at a position.
    fn solid(&mut self, at: [i32; 3]) -> bool;
    /// The y of the first free block above everything that stops motion.
    fn height(&mut self, x: i32, z: i32) -> Option<i32>;
}

/// The lowest y of a dimension and the highest that a portal reaches.
#[derive(Debug, Clone, Copy)]
pub(super) struct Span {
    pub(super) low: i32,
    pub(super) high: i32,
}

/// One block of a new portal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    Obsidian,
    Air,
}

/// The blocks of a new portal: first `frame`, then `portal`, which get no block updates, so
/// that the half-built portal does not break.
pub(super) struct Build {
    pub(super) frame: Vec<([i32; 3], Part)>,
    pub(super) portal: Vec<[i32; 3]>,
}

/// The two horizontal directions of a portal: along it, and in front of it.
#[derive(Clone, Copy)]
struct Frame {
    along: [i32; 2],
    front: [i32; 2],
}

impl Frame {
    /// The block `across` along, `front` in front and `up` above `from`.
    fn at(self, [x, y, z]: [i32; 3], across: i32, front: i32, up: i32) -> [i32; 3] {
        [
            x + self.along[0] * across + self.front[0] * front,
            y + up,
            z + self.along[1] * across + self.front[1] * front,
        ]
    }

    /// Whether a frame fits at `origin`, `front` blocks to the side.
    fn fits(self, ground: &mut impl Ground, origin: [i32; 3], front: i32) -> bool {
        (-1..3).all(|across| {
            ground.solid(self.at(origin, across, front, -1))
                && (0..4).all(|up| ground.replaceable(self.at(origin, across, front, up)))
        })
    }
}

/// The columns around `center` in vanilla's spiral order: east first, then south.
fn spiral(x: i32, z: i32) -> impl Iterator<Item = [i32; 2]> {
    const LEGS: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];
    // Leg `n` of the spiral is `n / 2 + 1` long.
    // The square is complete part of the way along leg `4 * REACH`.
    let side = usize::try_from(2 * REACH + 1).unwrap_or(0);
    let steps = (0..=4 * REACH).flat_map(|leg| {
        let step = LEGS[usize::try_from(leg % 4).unwrap_or(0)];
        core::iter::repeat_n(step, usize::try_from(leg / 2 + 1).unwrap_or(0))
    });
    let walk = steps.scan([x, z], |at, step| {
        *at = [at[0] + step[0], at[1] + step[1]];
        Some(*at)
    });
    core::iter::once([x, z]).chain(walk).take(side * side)
}

/// The places in one column where a portal can stand: the bottom of each run of free blocks
/// that is high enough.
fn floors(ground: &mut impl Ground, [x, z]: [i32; 2], span: Span) -> Vec<[i32; 3]> {
    let mut found = Vec::new();
    let mut y = ground
        .height(x, z)
        .map_or(span.low - 1, |h| h.min(span.high));
    while y >= span.low {
        let first = y;
        y -= 1;
        if !ground.replaceable([x, first, z]) {
            continue;
        }
        let mut low = first;
        while low > span.low && ground.replaceable([x, low - 1, z]) {
            low -= 1;
        }
        y = low - 1;
        let gap = first - low;
        if low + 4 <= span.high && (gap <= 0 || gap >= 3) {
            found.push([x, low, z]);
        }
    }
    found
}

/// The best place for a portal: the nearest with room for a player on both sides, else the
/// nearest with room for the frame.
fn site(ground: &mut impl Ground, ideal: [i32; 3], frame: Frame, span: Span) -> Option<[i32; 3]> {
    let distance = |p: [i32; 3]| -> u64 {
        let squares = p
            .iter()
            .zip(ideal)
            .map(|(a, b)| u64::from(a.abs_diff(b)).pow(2));
        squares.sum()
    };
    let mut roomy: Option<(u64, [i32; 3])> = None;
    let mut narrow: Option<(u64, [i32; 3])> = None;
    for column in spiral(ideal[0], ideal[2]) {
        for at in floors(ground, column, span) {
            if !frame.fits(ground, at, 0) {
                continue;
            }
            let far = distance(at);
            let nearer = |best: Option<(u64, [i32; 3])>| best.is_none_or(|(d, _)| d > far);
            if nearer(roomy) && frame.fits(ground, at, -1) && frame.fits(ground, at, 1) {
                roomy = Some((far, at));
            }
            if roomy.is_none() && nearer(narrow) {
                narrow = Some((far, at));
            }
        }
    }
    roomy.or(narrow).map(|(_, at)| at)
}

/// A cleared space on a new ledge of obsidian, for a portal with no room anywhere; its corner.
/// `None` when the dimension is too low for that.
fn ledge(
    blocks: &mut Vec<([i32; 3], Part)>,
    ideal: [i32; 3],
    frame: Frame,
    span: Span,
) -> Option<[i32; 3]> {
    let low = (span.low + 1).max(70);
    let high = span.high - 9;
    if high < low {
        return None;
    }
    let start = [ideal[0], ideal[1].clamp(low, high), ideal[2]];
    let corner = frame.at(start, -1, 0, 0);
    for front in -1..2 {
        for across in 0..2 {
            for up in -1..3 {
                let part = if up < 0 { Part::Obsidian } else { Part::Air };
                blocks.push((frame.at(corner, across, front, up), part));
            }
        }
    }
    Some(corner)
}

/// A portal near `ideal`; with no room anywhere it stands on a [`ledge`].
pub(super) fn build(
    ground: &mut impl Ground,
    ideal: [i32; 3],
    axis_x: bool,
    span: Span,
) -> Option<Build> {
    let frame = if axis_x {
        Frame {
            along: [1, 0],
            front: [0, 1],
        }
    } else {
        Frame {
            along: [0, 1],
            front: [-1, 0],
        }
    };
    let mut blocks = Vec::new();
    let corner = match site(ground, ideal, frame, span) {
        Some(at) => at,
        None => ledge(&mut blocks, ideal, frame, span)?,
    };
    for across in -1..3 {
        for up in -1..4 {
            if across == -1 || across == 2 || up == -1 || up == 3 {
                blocks.push((frame.at(corner, across, 0, up), Part::Obsidian));
            }
        }
    }
    let portal = (0..2)
        .flat_map(|across| (0..3).map(move |up| frame.at(corner, across, 0, up)))
        .collect();
    Some(Build {
        frame: blocks,
        portal,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Vanilla's spiral order, which decides between equally near places.
    #[test]
    fn the_spiral_goes_east_then_south_and_covers_its_square() {
        let columns: Vec<[i32; 2]> = spiral(0, 0).collect();
        let start = [[0, 0], [1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0], [-1, -1]];
        assert_eq!(columns[..start.len()], start);
        let missing = (-REACH..=REACH)
            .flat_map(|x| (-REACH..=REACH).map(move |z| [x, z]))
            .filter(|c| !columns.contains(c));
        assert_eq!(missing.count(), 0);
    }
}
