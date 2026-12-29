//! The speed, jump and health of a mount: drawn for a new one, and between those of its
//! parents for a foal, as vanilla does.

use orewyn::chunks::mobs::MobAttributes;
use orewyn::chunks::ticks::TickRandom;

/// The least and the most of a horse's `movement_speed`, `jump_strength` and `max_health`.
pub(in crate::behaviour) const SPEED: [f64; 2] = [0.1125, 0.3375];
pub(in crate::behaviour) const JUMP: [f64; 2] = [0.4, 1.0];
pub(in crate::behaviour) const HEALTH: [f64; 2] = [15.0, 30.0];

/// The steps of a random part.
const STEPS: u32 = 1 << 20;

/// A number from 0 to 1.
fn part(random: &mut TickRandom) -> f64 {
    f64::from(random.next_below(STEPS)) / f64::from(STEPS)
}

/// The mean of three parts.
fn middling(random: &mut TickRandom) -> f64 {
    (part(random) + part(random) + part(random)) / 3.0
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a health of at most 30 keeps what counts in an f32"
)]
const fn health(value: f64) -> f32 {
    value as f32
}

/// The values of a new mount, at `pace` when its type has one for all.
pub(in crate::behaviour) fn drawn(
    pace: Option<(f64, f64)>,
    random: &mut TickRandom,
) -> MobAttributes {
    // 15, and up to 7 and up to 8 more.
    let most = 15 + random.next_below(8) + random.next_below(9);
    let (speed, jump) = pace.unwrap_or_else(|| {
        // Each is the sum of three parts over its least, as in vanilla.
        let [low, high] = SPEED;
        let speed = low + (high - low) * middling(random);
        let [low, high] = JUMP;
        (speed, low + (high - low) * middling(random))
    });
    MobAttributes {
        speed,
        jump,
        health: health(f64::from(most)),
        strength: 0,
    }
}

/// One value of a foal: about the mean of its parents', farther off the more they differ.
fn between(a: f64, b: f64, [low, high]: [f64; 2], random: &mut TickRandom) -> f64 {
    let (a, b) = (a.clamp(low, high), b.clamp(low, high));
    let spread = (a - b).abs() + 0.3 * (high - low);
    let value = f64::midpoint(a, b) + spread * (middling(random) - 0.5);
    // One that falls outside comes back in by as much.
    if value > high {
        2.0 * high - value
    } else if value < low {
        2.0 * low - value
    } else {
        value
    }
}

/// The values of the foal of two mounts.
pub(in crate::behaviour) fn foal(
    [a, b]: [MobAttributes; 2],
    random: &mut TickRandom,
) -> MobAttributes {
    let most = between(f64::from(a.health), f64::from(b.health), HEALTH, random);
    MobAttributes {
        speed: between(a.speed, b.speed, SPEED, random),
        jump: between(a.jump, b.jump, JUMP, random),
        health: health(most),
        strength: 0,
    }
}
