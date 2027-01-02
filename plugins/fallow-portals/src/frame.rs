//! What lighting a Nether portal needs beside Orewyn's rule of its frame.

use orewyn::chunks::portal::{Cell, Shape, find};

/// The empty frame that fire at `pos` lights, the x axis first, as vanilla's `PortalShape`.
pub(crate) fn find_empty(cell: impl Fn([i32; 3]) -> Cell, pos: [i32; 3]) -> Option<Shape> {
    [true, false]
        .into_iter()
        .map(|axis_x| find(&cell, pos, axis_x, i32::MIN))
        .find(|s| s.is_valid() && s.portals == 0)
}

/// The blocks inside `shape`.
pub(crate) fn blocks(shape: Shape) -> impl Iterator<Item = [i32; 3]> {
    // A frame runs from its bottom left to the west, or to the south.
    let (dx, dz) = if shape.axis_x { (-1, 0) } else { (0, 1) };
    let [x, y, z] = shape.bottom_left;
    (0..shape.height).flat_map(move |up| {
        (0..shape.width).map(move |across| {
            [
                x.saturating_add(across.saturating_mul(dx)),
                y.saturating_add(up),
                z.saturating_add(across.saturating_mul(dz)),
            ]
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame around `width` by `height` blocks from (0, 1, 0), along x or along z.
    fn framed(axis_x: bool, width: i32, height: i32) -> impl Fn([i32; 3]) -> Cell {
        move |[x, y, z]| {
            let (along, off) = if axis_x { (x, z) } else { (z, x) };
            let inside = off == 0 && (0..width).contains(&along) && (1..=height).contains(&y);
            let ring = off == 0 && (-1..=width).contains(&along) && (0..=height + 1).contains(&y);
            match (inside, ring) {
                (true, _) => Cell::Open,
                (false, true) => Cell::Frame,
                _ => Cell::Other,
            }
        }
    }

    #[test]
    fn the_blocks_of_an_empty_frame_are_its_inside_on_either_axis() {
        for (axis_x, pos) in [(true, [1, 3, 0]), (false, [0, 3, 1])] {
            let cell = framed(axis_x, 2, 3);
            let shape = find_empty(&cell, pos).expect("a frame");
            assert_eq!((shape.axis_x, shape.width, shape.height), (axis_x, 2, 3));
            assert_eq!(blocks(shape).count(), 6);
            assert!(blocks(shape).all(|p| cell(p) == Cell::Open));
        }
    }

    #[test]
    fn a_frame_that_is_too_small_or_too_large_is_none() {
        for (width, height) in [(1, 3), (2, 2), (22, 3), (2, 22)] {
            assert_eq!(find_empty(framed(true, width, height), [0, 1, 0]), None);
        }
    }
}
