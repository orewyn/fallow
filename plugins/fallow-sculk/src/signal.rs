//! The redstone signal of a sensor.

/// How many blocks far a sensor hears: the range of `Listener::block`.
const RANGE: u8 = 8;

/// The redstone signal of a vibration made `distance` blocks away: 15 next to the sensor,
/// less the farther it was, and at least 1.
pub(crate) fn signal(distance: f64) -> u8 {
    let per_block = f64::from(15.0_f32 / f32::from(RANGE));
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a distance is not negative and a cast saturates, which floors the product"
    )]
    let lost = (per_block * distance) as u8;
    15_u8.saturating_sub(lost).max(1)
}

#[cfg(test)]
mod tests {
    use super::signal;

    #[test]
    fn the_signal_falls_with_the_distance() {
        let at = [0.0, 1.0, 2.0, 5.0, 7.9, 8.0, 40.0].map(signal);
        assert_eq!(at, [15, 14, 12, 6, 1, 1, 1]);
    }
}
