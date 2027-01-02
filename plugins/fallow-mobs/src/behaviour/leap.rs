//! The leap of vanilla's `LeapAtTargetGoal`: from a few blocks away a mob pushes off the ground
//! at its target.

use orewyn::chunks::Vec3;
use orewyn::chunks::mobs::{Jet, MobSenses};
use orewyn::chunks::ticks::TickRandom;

use super::body::distance_sq;

/// It leaps from farther than the first of these distances and nearer than the second.
const FROM: [f64; 2] = [2.0, 4.0];
/// One chance in this many at each full tick.
const CHANCE: u32 = 3;
/// The speed of the leap to the sides, what it keeps of its own, and its speed upwards.
const PUSH: f64 = 0.4;
const KEEPS: f64 = 0.2;

/// The push of a mob on the ground at `target`, if it leaps now.
pub(super) fn at(senses: &MobSenses<'_>, target: Vec3, random: &mut TickRandom) -> Option<Jet> {
    let [near, far] = FROM.map(|d| d * d);
    let away = distance_sq(senses.feet, target);
    if away < near || away > far || random.next_below(CHANCE) != 0 {
        return None;
    }
    let off = target - senses.feet;
    let flat = libm::sqrt(off.x * off.x + off.z * off.z);
    let part = if flat > 1.0e-7 { PUSH / flat } else { 0.0 };
    let own = senses.velocity;
    Some(Jet::Push(Vec3::new(
        off.x * part + own.x * KEEPS,
        PUSH,
        off.z * part + own.z * KEEPS,
    )))
}
