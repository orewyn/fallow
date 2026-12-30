//! Walking after whoever holds the leash, as in vanilla 26.4.1: up to 2 blocks, whatever the goals
//! ask. The pull of a taut leash and its break are the kernel's, as no mind decides them.

use super::Wanted;
use super::body::distance_sq;
use orewyn::chunks::Vec3;

/// How near the mob comes to its holder.
const NEAR: f64 = 2.0;
/// The speed modifier of following a leash.
const SPEED: f32 = 1.0;

pub(super) fn wanted(feet: Vec3, holder: Vec3) -> Wanted {
    if distance_sq(feet, holder) > NEAR * NEAR {
        Wanted::Follow(holder, SPEED)
    } else {
        Wanted::Stay
    }
}
