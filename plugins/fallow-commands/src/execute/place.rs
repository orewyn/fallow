//! The arithmetic of places: `align`, `facing` and the scale of dimensions.

use orewyn::prelude::*;

/// `position` with the axes of `axes` rounded down.
pub(super) fn align(position: Vec3, swizzle: &str) -> Result<Vec3, Error> {
    let mut wanted = [false; 3];
    for c in swizzle.chars() {
        let axis = "xyz".find(c).and_then(|at| wanted.get_mut(at));
        match axis {
            Some(axis) if !*axis => *axis = true,
            _ => {
                return Err(Error::new(
                    "Invalid swizzle, expected combination of 'x', 'y' and 'z'",
                ));
            }
        }
    }
    let Vec3 { x, y, z } = position;
    let [x, y, z] = [(x, wanted[0]), (y, wanted[1]), (z, wanted[2])]
        .map(|(v, on)| if on { libm::floor(v) } else { v });
    Ok([x, y, z].into())
}

/// The rotation that looks from `from` to `to`.
#[allow(clippy::cast_possible_truncation, reason = "angles are small")]
pub(super) fn facing(from: Vec3, to: Vec3) -> Rotation {
    let (x, y, z) = (to.x - from.x, to.y - from.y, to.z - from.z);
    let level = libm::hypot(x, z);
    let wrap = |degrees: f64| {
        let turned = libm::fmod(degrees + 180.0, 360.0);
        let turned = if turned < 0.0 { turned + 360.0 } else { turned };
        (turned - 180.0) as f32
    };
    let yaw = wrap(libm::atan2(z, x).to_degrees() - 90.0);
    let pitch = wrap(-libm::atan2(y, level).to_degrees());
    [yaw, pitch].into()
}

/// How far the nether's coordinates are from the overworld's.
pub(super) fn scale(dimension: &str) -> f64 {
    if dimension == "minecraft:the_nether" {
        8.0
    } else {
        1.0
    }
}

/// The block that a point is in.
#[allow(clippy::cast_possible_truncation, reason = "a world ends far before")]
pub(super) fn block(at: Vec3) -> [i32; 3] {
    [at.x, at.y, at.z].map(|v| libm::floor(v) as i32)
}
