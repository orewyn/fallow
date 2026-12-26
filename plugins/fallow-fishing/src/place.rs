//! Where a fish shows around a bobber.

/// The block that holds a position.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    reason = "positions in a world fit an i32"
)]
pub fn block_of(at: [f64; 3]) -> [i32; 3] {
    at.map(|v| libm::floor(v) as i32)
}

/// The position `distance` blocks from the bobber at `at` towards `angle` degrees, at the
/// top of the block that holds the bobber.
#[must_use]
pub fn toward(at: [f64; 3], angle: f32, distance: f64) -> [f64; 3] {
    let angle = f64::from(angle.to_radians());
    [
        at[0] + libm::sin(angle) * distance,
        libm::floor(at[1]) + 1.0,
        at[2] + libm::cos(angle) * distance,
    ]
}
