//! The batch path of Perlin and smeared Perlin noise over a volume.
//!
//! Vanilla computes the Y part of each corner dot product apart from the XZ part, and
//! reuses the XZ part while the lattice Y stays the same, so the sums round differently
//! from the single point path. This code keeps that order.
//!
//! The Y part is the same for every column of the volume, so it is computed once
//! (`rows`). Then only the corners and the blend are left. [`scalar`] does them point by
//! point and is the reference; `simd` does a row in each lane, on AVX2 and AVX-512, and
//! must give the same bits ([ADR 0361]).
//!
//! [ADR 0361]: ../../../../../docs/adr/0361-noise-volumes-blend-rows-in-simd-lanes.md

mod rows;
mod scalar;

use crate::math::java;

use super::gradient::GradientNoise;
use crate::math::{floor, smoothstep};
use crate::volume::Volume;
use rows::Rows;

/// `computeFudgeY`: the Y offset that smearing subtracts.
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

/// `PerlinNoise.addToVolume` and, with `fudge_y_scale`, `SmearedPerlinNoise.addToVolume`.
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
    sample_at(&pass, buffer);
}

/// Runs `pass`, [`rows::ROWS`] rows at a time.
///
/// A plugin detects no CPU and is built without `simd128`, so there is only the scalar code.
fn sample_at(pass: &Pass, buffer: &mut [f32]) {
    let columns = pass.volume.size_x * pass.volume.size_z;
    let mut start = 0;
    while start < pass.volume.size_y {
        scalar::sample(pass, &Rows::new(pass, start), 0..columns, buffer);
        start += rows::ROWS;
    }
}
