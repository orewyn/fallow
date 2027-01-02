//! What a witch of vanilla 26.4.1 throws and drinks, and how it aims, from what
//! `Witch.performRangedAttack` and `Witch.aiStep` do. The plugin asks the instance for the
//! facts and carries out the choice.

use orewyn::chunks::Vec3;

/// The blocks from which a witch throws and stops walking.
pub const THROW_WITHIN: f64 = 10.0;
/// The ticks between two throws.
pub const THROW_EVERY: u32 = 60;
/// The ticks that one drink takes.
pub const DRINK_TICKS: u32 = 32;
/// The `max_health` of a witch.
pub const WITCH_HEALTH: f32 = 26.0;

/// The speed of a thrown potion and its inaccuracy, which `Projectile.shoot` scales.
const SHOT: [f64; 2] = [0.75, 8.0 * 0.017_227_5];

/// What a witch knows of the one it throws at.
#[derive(Debug, Clone, Copy, Default)]
pub struct Victim {
    /// The blocks to it on the ground.
    pub far: f64,
    /// Its health.
    pub health: f32,
    /// It has Slowness.
    pub slowed: bool,
    /// It has Poison.
    pub poisoned: bool,
    /// It has Weakness.
    pub weakened: bool,
}

/// The potion that a witch throws at `victim`. `roll` is from 0 to below 1.
#[must_use]
pub fn thrown(victim: &Victim, roll: f32) -> &'static str {
    if victim.far >= 8.0 && !victim.slowed {
        "minecraft:slowness"
    } else if victim.health >= 8.0 && !victim.poisoned {
        "minecraft:poison"
    } else if victim.far <= 3.0 && !victim.weakened && roll < 0.25 {
        "minecraft:weakness"
    } else {
        "minecraft:harming"
    }
}

/// What a witch knows of itself when it thinks of a drink.
#[derive(Debug, Clone, Copy, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent facts, not a state"
)]
pub struct Need {
    /// Its eyes are under water.
    pub under_water: bool,
    /// It burns.
    pub burning: bool,
    /// It has lost health.
    pub hurt: bool,
    /// Its target is more than 11 blocks away.
    pub far_from_target: bool,
    /// It has Water Breathing.
    pub breathes: bool,
    /// It has Fire Resistance.
    pub fireproof: bool,
    /// It has Speed.
    pub swift: bool,
}

/// What a drink gives: an effect and its ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Drink {
    /// The potion in its hand.
    pub potion: &'static str,
    /// The effect that it gives.
    pub effect: &'static str,
    /// For how long.
    pub ticks: i32,
}

const fn drink(potion: &'static str, effect: &'static str, ticks: i32) -> Drink {
    Drink {
        potion,
        effect,
        ticks,
    }
}

/// What a witch starts to drink in this tick. Each of `rolls` is from 0 to below 1.
#[must_use]
pub fn drunk(need: Need, rolls: [f32; 4]) -> Option<Drink> {
    let [water, fire, heal, run] = rolls;
    if water < 0.15 && need.under_water && !need.breathes {
        Some(drink(
            "minecraft:water_breathing",
            "minecraft:water_breathing",
            3600,
        ))
    } else if fire < 0.15 && need.burning && !need.fireproof {
        Some(drink(
            "minecraft:fire_resistance",
            "minecraft:fire_resistance",
            3600,
        ))
    } else if heal < 0.05 && need.hurt {
        Some(drink("minecraft:healing", "minecraft:instant_health", 1))
    } else if run < 0.5 && need.far_from_target && !need.swift {
        Some(drink("minecraft:swiftness", "minecraft:speed", 3600))
    } else {
        None
    }
}

/// The blocks between `a` and `b` on the ground.
#[must_use]
pub fn ground(a: Vec3, b: Vec3) -> f64 {
    libm::hypot(b.x - a.x, b.z - a.z)
}

/// Where a potion starts and its velocity, from a witch with its eyes at `eyes` to a target
/// with its eyes at `at`. Each of `spread` is from -1 to 1.
///
/// `ponytail:` it does not lead a target that moves, as a mind is not told how one moves.
/// It starts clear of the witch, as a plugin cannot name a mob as the one who shot.
/// Upgrade path: the shooter of `spawn_projectile` in Orewyn.
#[must_use]
pub fn throw(eyes: Vec3, at: Vec3, spread: [f64; 3]) -> (Vec3, Vec3) {
    const CLEAR: f64 = 0.8;
    let (dx, dz) = (at.x - eyes.x, at.z - eyes.z);
    let far = ground(eyes, at);
    let dy = at.y - 1.1 - eyes.y + far * 0.2;
    let long = libm::sqrt(dx * dx + dy * dy + dz * dz).max(1.0e-6);
    let [speed, scatter] = SHOT;
    let way = |d: f64, off: f64| (d / long + off * scatter) * speed;
    let [x, y, z] = spread;
    let out = CLEAR / far.max(CLEAR);
    let from = Vec3::new(eyes.x + dx * out, eyes.y - 0.1, eyes.z + dz * out);
    (from, Vec3::new(way(dx, x), way(dy, y), way(dz, z)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_witch_chooses_what_vanilla_chooses() {
        let well = Victim {
            far: 9.0,
            health: 20.0,
            ..Victim::default()
        };
        assert_eq!(thrown(&well, 0.9), "minecraft:slowness");
        let near = Victim { far: 5.0, ..well };
        assert_eq!(thrown(&near, 0.9), "minecraft:poison");
        let close = Victim {
            far: 2.0,
            health: 6.0,
            ..well
        };
        assert_eq!(thrown(&close, 0.1), "minecraft:weakness");
        assert_eq!(thrown(&close, 0.9), "minecraft:harming");
    }

    #[test]
    fn a_witch_drinks_what_it_needs() {
        let all = Need {
            under_water: true,
            burning: true,
            hurt: true,
            far_from_target: true,
            ..Need::default()
        };
        let effect = |need| drunk(need, [0.0; 4]).map(|d| d.effect);
        assert_eq!(effect(all), Some("minecraft:water_breathing"));
        let dry = Need {
            under_water: false,
            ..all
        };
        assert_eq!(effect(dry), Some("minecraft:fire_resistance"));
        let cool = Need {
            burning: false,
            ..dry
        };
        assert_eq!(effect(cool), Some("minecraft:instant_health"));
        assert_eq!(effect(Need::default()), None);
        assert_eq!(drunk(all, [0.9; 4]), None);
    }
}
