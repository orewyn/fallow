//! What a projectile does to the block that it hits: it breaks a chorus flower, dripstone and a
//! sulfur spike, and makes amethyst chime.

use orewyn::blocks::{Level, Strike, StrikeOutcome};
use orewyn::prelude::*;

/// Vanilla's `#impact_projectiles`, of those that the server flies, which break blocks.
const BREAKS: [&str; 8] = [
    "arrow",
    "trident",
    "snowball",
    "ice_ball",
    "egg",
    "small_fireball",
    "wind_charge",
    "firework_rocket",
];

/// The least speed at which a trident breaks dripstone.
const SHATTERS: f64 = 0.6;

/// Vanilla's `onProjectileHit` of chorus flowers, speleothems and amethyst. A block that claims
/// `projectile-hit` for another reason is left alone.
pub fn struck(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    at: BlockPos,
    strike: &Strike,
) -> StrikeOutcome {
    let Some(state) = level.get(at) else {
        return StrikeOutcome::Nothing;
    };
    let name = match ctx.block_state_name(state) {
        Ok(name) => name,
        Err(e) => {
            ctx.warn(format!(
                "could not read the block that a projectile hit: {e}"
            ));
            return StrikeOutcome::Nothing;
        }
    };
    match name.split('[').next().unwrap_or_default() {
        block if breaks(block, strike) => StrikeOutcome::Break,
        "minecraft:amethyst_block"
        | "minecraft:budding_amethyst"
        | "minecraft:amethyst_cluster"
        | "minecraft:large_amethyst_bud"
        | "minecraft:medium_amethyst_bud"
        | "minecraft:small_amethyst_bud" => {
            chime(ctx, level, at);
            StrikeOutcome::Nothing
        }
        _ => StrikeOutcome::Nothing,
    }
}

/// Whether the projectile breaks `block`, as the game rules let it.
fn breaks(block: &str, strike: &Strike) -> bool {
    let projectile = strike.projectile.as_str();
    if !(strike.may_interact && strike.breaks_blocks && BREAKS.contains(&projectile)) {
        return false;
    }
    match block {
        "minecraft:chorus_flower" => true,
        "minecraft:pointed_dripstone" | "minecraft:sulfur_spike" => {
            projectile == "trident" && strike.speed > SHATTERS
        }
        _ => false,
    }
}

fn chime(ctx: &mut Ctx, level: &Level<'_>, at: BlockPos) {
    #[expect(clippy::cast_possible_truncation, reason = "a pitch from 0.5 to 1.7")]
    let pitch = (0.5 + level.random(at).unit() * 1.2) as f32;
    let sound = Sound::new("block.amethyst_block.chime")
        .category(SoundCategory::Block)
        .pitch(pitch);
    let centre = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
    if let Err(e) = ctx.play_sound_at(level.world(), &sound, centre) {
        ctx.warn(format!("could not chime the amethyst: {e}"));
    }
}

// The plugin harness cannot throw a trident, so the rule is checked here.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fast_trident_breaks_dripstone_and_sulfur_spikes_while_it_may() {
        let strike = |projectile: &str, speed, may_interact| Strike {
            face: 4,
            point: Vec3::new(0.0, 0.0, 0.0),
            projectile: projectile.into(),
            speed,
            burns: false,
            may_interact,
            breaks_blocks: true,
            shooter: None,
        };
        for block in ["minecraft:pointed_dripstone", "minecraft:sulfur_spike"] {
            assert!(breaks(block, &strike("trident", 2.5, true)));
            assert!(!breaks(block, &strike("trident", 0.5, true)));
            assert!(!breaks(block, &strike("trident", 2.5, false)));
            assert!(!breaks(block, &strike("arrow", 2.5, true)));
        }
    }
}
