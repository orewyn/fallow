//! The helpers the aquifer uses, on doubles.

use crate::math::lerp;

/// Maps a value from one range to another.
pub(super) fn map(v: f64, from_min: f64, from_max: f64, to_min: f64, to_max: f64) -> f64 {
    lerp((v - from_min) / (from_max - from_min), to_min, to_max)
}

/// Maps a value from one range to another, clamped.
pub(super) fn clamped_map(v: f64, from_min: f64, from_max: f64, to_min: f64, to_max: f64) -> f64 {
    let f = (v - from_min) / (from_max - from_min);
    if f < 0.0 {
        to_min
    } else if f > 1.0 {
        to_max
    } else {
        lerp(f, to_min, to_max)
    }
}
