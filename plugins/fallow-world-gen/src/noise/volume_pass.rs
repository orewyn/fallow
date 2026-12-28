//! The batch path of Perlin and smeared Perlin noise over a volume.
//!
//! Vanilla computes the Y part of each corner dot product apart from the XZ part, and
//! reuses the XZ part while the lattice Y stays the same, so the sums round differently
//! from the single point path. This code keeps that order.
//!
//! The Y part is the same for every column of the volume, so it is computed once
//! (`rows`). Then only the corners and the blend are left, which are done point by point.
//! A plugin detects no CPU and is built without `simd128`, so there is only the scalar code.

mod rows;

use crate::math::java;

use super::gradient::GradientNoise;
use crate::math::{floor, lerp3, smoothstep};
use crate::volume::Volume;
use rows::Rows;

/// The Y offset that smearing subtracts.
pub(super) fn compute_fudge_y(original_y: f64, relative_y: f64, fudge_y_scale: f64) -> f64 {
    let limit = if original_y >= 0.0 && original_y < relative_y {
        original_y
    } else {
        relative_y
    };
    f64::from(floor(limit / fudge_y_scale + f64::from(1.0e-7_f32))) * fudge_y_scale
}

/// One noise over one volume.
struct Pass<'a> {
    noise: &'a GradientNoise,
    fudge_y_scale: Option<f64>,
    volume: &'a Volume,
    xz_scale: f64,
    y_scale: f64,
    amplitude: f32,
}

/// What all points of one column of a volume share.
#[derive(Clone, Copy)]
struct Column {
    /// The permuted lattice X of the two X sides of the cell.
    lattice: (i32, i32),
    floor_z: i32,
    rx: f32,
    rz: f32,
    alpha_x: f32,
    alpha_z: f32,
}

impl Pass<'_> {
    /// The column at `index`, counted with Z fastest, as the buffer is.
    fn column(&self, index: usize) -> Column {
        let (n, volume) = (self.noise, self.volume);
        let (ix, iz) = (index / volume.size_z, index % volume.size_z);
        let x = GradientNoise::wrap(f64::from(volume.block_x(ix)) * self.xz_scale) + n.offset[0];
        let z = GradientNoise::wrap(f64::from(volume.block_z(iz)) * self.xz_scale) + n.offset[2];
        let (floor_x, floor_z) = (floor(x), floor(z));
        let rx = java::d2f(x - f64::from(floor_x));
        let rz = java::d2f(z - f64::from(floor_z));
        Column {
            lattice: (n.permute(floor_x), n.permute(floor_x.wrapping_add(1))),
            floor_z,
            rx,
            rz,
            alpha_x: smoothstep(rx),
            alpha_z: smoothstep(rz),
        }
    }

    /// The corners of the cell of `column` that lie on the lattice Y `lattice_y`. A cell is
    /// the face at its `floor_y` and the face one above.
    #[inline]
    fn face(&self, column: &Column, lattice_y: i32) -> Face {
        let n = self.noise;
        let (x0, x1) = column.lattice;
        let (rx, rz) = (column.rx, column.rz);
        let xy0 = n.permute(x0.wrapping_add(lattice_y));
        let xy1 = n.permute(x1.wrapping_add(lattice_y));
        let corner = |xy: i32, dz: i32, fx: f32, fz: f32| {
            let g = n.permute_to_grad(xy.wrapping_add(column.floor_z).wrapping_add(dz));
            (g[0] * fx + g[2] * fz, g[1])
        };
        let c = [
            corner(xy0, 0, rx, rz),
            corner(xy1, 0, rx - 1.0, rz),
            corner(xy0, 1, rx, rz - 1.0),
            corner(xy1, 1, rx - 1.0, rz - 1.0),
        ];
        Face {
            dxz: c.map(|c| c.0),
            gy: c.map(|c| c.1),
        }
    }
}

/// The XZ dot products and Y gradient components of four corners, in the order (x, z):
/// 00, 10, 01, 11.
#[derive(Clone, Copy, Default)]
struct Face {
    dxz: [f32; 4],
    gy: [f32; 4],
}

impl Face {
    /// The four dot products at `y` above this face.
    #[inline]
    fn dots(&self, y: f32) -> [f32; 4] {
        core::array::from_fn(|i| self.dxz[i] + self.gy[i] * y)
    }
}

/// Adds Perlin noise to a volume and, with `fudge_y_scale`, smeared noise.
pub(super) fn sample_volume(
    noise: &GradientNoise,
    fudge_y_scale: Option<f64>,
    buffer: &mut [f32],
    volume: &Volume,
    xz_scale: f64,
    y_scale: f64,
    amplitude: f32,
) {
    let pass = Pass {
        noise,
        fudge_y_scale,
        volume,
        xz_scale,
        y_scale,
        amplitude,
    };
    for start in (0..volume.size_y).step_by(rows::ROWS) {
        sample_rows(&pass, &Rows::new(&pass, start), buffer);
    }
}

/// Adds `rows` of every column of the volume to `buffer`.
fn sample_rows(pass: &Pass, rows: &Rows, buffer: &mut [f32]) {
    let size_y = pass.volume.size_y;
    for index in 0..pass.volume.size_x * pass.volume.size_z {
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
