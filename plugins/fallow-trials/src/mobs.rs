//! What the plugin must know of the mobs that vanilla's spawners send.

/// The most hit points of a mob of `kind`.
#[must_use]
pub fn health(kind: &str) -> f32 {
    match kind {
        "breeze" => 30.0,
        "spider" | "bogged" => 16.0,
        "cave_spider" => 12.0,
        "silverfish" => 8.0,
        // A slime of size 2: the size is not set, see the README.
        "slime" => 4.0,
        _ => 20.0,
    }
}

/// The blocks of height that a mob of `kind` needs.
#[must_use]
pub fn height(kind: &str) -> i32 {
    match kind {
        "spider" | "cave_spider" | "silverfish" | "slime" => 1,
        _ => 2,
    }
}

/// The blocks of width that a mob of `kind` needs.
#[must_use]
pub fn width(kind: &str) -> f64 {
    match kind {
        "spider" => 1.4,
        "cave_spider" => 0.7,
        "silverfish" => 0.4,
        "slime" => 1.04,
        _ => 0.6,
    }
}

/// The block that `position` is in.
#[must_use]
#[expect(clippy::cast_possible_truncation, reason = "a world is within i32")]
pub fn block_of(position: [f64; 3]) -> [i32; 3] {
    position.map(|v| libm::floor(v) as i32)
}
