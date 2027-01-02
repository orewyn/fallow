//! Whether someone looks at a point, as vanilla's `isLookingAtMe` does.

use orewyn::chunks::Vec3;

/// How far off the exact direction a look may be, over the distance.
const CONE: f64 = 0.025;

/// The blocks from `a` to `b`.
#[must_use]
pub fn distance(a: Vec3, b: Vec3) -> f64 {
    let off = [a.x - b.x, a.y - b.y, a.z - b.z];
    libm::sqrt(off.iter().map(|v| v * v).sum())
}

/// Whether a look from `eye` to `yaw` and `pitch` goes to `at`. Blocks in between are left to
/// the caller.
#[must_use]
pub fn looks_at(eye: Vec3, yaw: f32, pitch: f32, at: Vec3) -> bool {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    let flat = libm::cos(pitch);
    let look = [
        -libm::sin(yaw) * flat,
        -libm::sin(pitch),
        libm::cos(yaw) * flat,
    ];
    let way = [at.x - eye.x, at.y - eye.y, at.z - eye.z];
    let long = libm::sqrt(way.iter().map(|v| v * v).sum());
    let along: f64 = look.iter().zip(way).map(|(a, b)| a * b).sum();
    long > 0.0 && along / long > 1.0 - CONE / long
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_look_straight_at_a_point_meets_it_and_one_past_it_does_not() {
        let eye = Vec3::new(0.0, 1.6, 0.0);
        let ahead = Vec3::new(0.0, 1.6, 10.0);
        assert!(looks_at(eye, 0.0, 0.0, ahead));
        assert!(!looks_at(eye, 6.0, 0.0, ahead));
        assert!(!looks_at(eye, 180.0, 0.0, ahead));
        assert!(looks_at(eye, -90.0, 0.0, Vec3::new(5.0, 1.6, 0.0)));
    }
}
