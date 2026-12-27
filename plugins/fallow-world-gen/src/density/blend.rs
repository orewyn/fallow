//! The values of the blend functions: those of the thread's blender, else the fallbacks of
//! new chunks.

use crate::blending;

/// Whether no blender is set, so that every blend function is its fallback. Then none needs
/// to be computed, and a blended density is its input, which bounds and cells can work with.
/// A server says of every overworld that it may hold old chunks, so most chunks of a
/// blending graph are such.
pub(super) fn idle() -> bool {
    blending::current().is_none()
}

pub(super) fn alpha(x: i32, z: i32) -> f32 {
    blending::current().map_or(1.0, |b| b.alpha_and_offset(x, z).0)
}

pub(super) fn offset(x: i32, z: i32) -> f32 {
    blending::current().map_or(0.0, |b| b.alpha_and_offset(x, z).1)
}

pub(super) fn density(x: i32, y: i32, z: i32, noise: f32) -> f32 {
    blending::current().map_or(noise, |b| b.density(x, y, z, noise))
}
