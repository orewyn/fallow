//! One column at a time: the reference for the SIMD kernel, and the path for CPUs without
//! SIMD and for volumes with few columns.

use core::ops::Range;

use super::rows::Rows;
use super::{Face, Pass};
use crate::math::lerp3;

/// Adds the rows of the columns in `columns` to `buffer`.
pub(super) fn sample(pass: &Pass, rows: &Rows, columns: Range<usize>, buffer: &mut [f32]) {
    let size_y = pass.volume.size_y;
    for index in columns {
        let column = pass.column(index);
        let base = index * size_y + rows.start;
        let Some(out) = buffer.get_mut(base..base + rows.len) else {
            continue;
        };
        let (mut low, mut high) = (Face::default(), Face::default());
        let mut last_floor_y = None;
        let points = rows.floor_y.iter().zip(&rows.y).zip(&rows.alpha);
        for (slot, ((&floor_y, &y), &alpha_y)) in out.iter_mut().zip(points) {
            if last_floor_y != Some(floor_y) {
                // A step of one cell up keeps the face that the two cells share.
                low = if last_floor_y == Some(floor_y.wrapping_sub(1)) {
                    high
                } else {
                    pass.face(&column, floor_y)
                };
                high = pass.face(&column, floor_y.wrapping_add(1));
                last_floor_y = Some(floor_y);
            }
            let (l, h) = (low.dots(y), high.dots(y - 1.0));
            let value = lerp3(
                column.alpha_x,
                alpha_y,
                column.alpha_z,
                l[0],
                l[1],
                h[0],
                h[1],
                l[2],
                l[3],
                h[2],
                h[3],
            );
            *slot += pass.amplitude * value;
        }
    }
}
