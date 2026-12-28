//! The kernels of a beard, and what one offset from a piece adds.

use crate::math::Float as _;
use crate::math::java;
use crate::sync::LazyLock;
use alloc::vec::Vec;

/// The reach of a beard around a piece, in blocks.
pub(super) const REACH: i32 = 12;
/// The side of the kernel.
pub(super) const SIDE: usize = 24;

/// `BEARD_KERNEL`, indexed `z * 576 + x * 24 + y`.
pub(super) static KERNEL: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let at = |i: usize| f64::from(java::count(i % SIDE) - REACH);
    let entry = |i: usize| {
        let (x, y, z) = (at(i / SIDE), at(i) + 0.5, at(i / (SIDE * SIDE)));
        let distance = x * x + y * y + z * z;
        java::d2f(core::f64::consts::E.powf(-distance / 16.0))
    };
    (0..SIDE * SIDE * SIDE).map(entry).collect()
});

/// The terrain adaptation with the Y offset as height above ground, indexed as [`KERNEL`].
pub(super) static THIN: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let at = |i: usize| java::count(i % SIDE) - REACH;
    let entry = |(i, w): (usize, &f32)| slope(at(i / SIDE), at(i / (SIDE * SIDE)), at(i)) * *w;
    KERNEL.iter().enumerate().map(entry).collect()
});

/// A fast approximation of the inverse square root.
fn fast_inverse_sqrt(x: f64) -> f64 {
    let half = 0.5 * x;
    let bits = 6_910_469_410_427_058_090_i64 - (x.to_bits().cast_signed() >> 1);
    let guess = f64::from_bits(bits.cast_unsigned());
    guess * (1.5 - half * guess * guess)
}

pub(super) fn bury(dx: f32, dy: f32, dz: f32) -> f32 {
    let distance = dx * dx + dy * dy + dz * dz;
    if distance >= 36.0 {
        0.0
    } else {
        1.0 - java::d2f(f64::from(distance).sqrt()) / 6.0
    }
}

/// The factor put on the kernel.
pub(super) fn slope(dx: i32, dz: i32, to_ground: i32) -> f32 {
    let up = java::i2f(to_ground) + 0.5;
    let (fx, fz) = (java::i2f(dx), java::i2f(dz));
    let distance = fx * fx + up * up + fz * fz;
    -up * java::d2f(fast_inverse_sqrt(f64::from(distance / 2.0))) / 2.0
}

/// The place of an offset in [`KERNEL`], if it has one.
pub(super) fn index(dx: i32, dy: i32, dz: i32) -> Option<usize> {
    let at = |d: i32| usize::try_from(d + REACH).ok().filter(|&i| i < SIDE);
    Some((at(dz)? * SIDE + at(dx)?) * SIDE + at(dy)?)
}
