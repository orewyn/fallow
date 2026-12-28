//! The calls on the instance that the axolotls of `fallow:mobs` need.

use alloc::format;

use fallow_mobs::AXOLOTL;
use fallow_mobs::axolotls::{Axolotls, DRY_DAMAGE, PLAYS_DEAD};
use fallow_nearby::feet;
use orewyn::prelude::*;

/// How far from the axolotl the player can be whom it helps.
const HELPS: f64 = 20.0;
/// The ticks of regeneration that one help adds, and the most.
const ADDS: i32 = 100;
const MOST: i32 = 2_400;
/// The damage types of a hit by someone.
const BY_SOMEONE: [&str; 6] = [
    "arrow",
    "mob_attack",
    "mob_attack_no_aggro",
    "mob_projectile",
    "player_attack",
    "trident",
];

fn bare(name: &str) -> &str {
    name.strip_prefix("minecraft:").unwrap_or(name)
}

/// Hurts those that are out of water too long.
pub(super) fn dry_out(ctx: &mut Ctx, dry: Vec<u128>) {
    for uuid in dry {
        let uuid = format!("{uuid:032x}");
        if let Err(e) = ctx.damage_any(&uuid, "minecraft:dry_out", DRY_DAMAGE) {
            ctx.warn(format!("could not dry an axolotl out: {e}"));
        }
    }
}

/// One that someone hurts in water may play dead, and heals.
pub(super) fn hurt(ctx: &mut Ctx, axolotls: &mut Axolotls, event: &EntityDamage) {
    let by_someone = event.attacker.is_some() || BY_SOMEONE.contains(&bare(&event.kind));
    if bare(&event.entity.kind) != "axolotl" || !by_someone {
        return;
    }
    if !axolotls.hurt(event.entity.uuid, event.damage, AXOLOTL.health) {
        return;
    }
    let uuid = format!("{:032x}", event.entity.uuid);
    let ticks = i32::try_from(PLAYS_DEAD).unwrap_or(i32::MAX);
    if let Err(e) = ctx.add_effect_any(&uuid, "minecraft:regeneration", 0, ticks, true) {
        ctx.warn(format!("could not heal an axolotl: {e}"));
    }
}

fn reward(ctx: &mut Ctx, player: PlayerHandle) -> Result<(), Error> {
    let had = ctx.effects(player)?;
    let had = had.iter().find(|e| bare(&e.name) == "regeneration");
    let ticks = had.map_or(0, |e| e.duration);
    if (0..MOST).contains(&ticks) {
        let ticks = (ticks + ADDS).min(MOST);
        ctx.add_effect(player, "minecraft:regeneration", 0, ticks, true)?;
    }
    ctx.remove_effect(player, "minecraft:mining_fatigue")
}

/// A player who kills what an axolotl near them fought gets its help.
pub(super) fn killed(ctx: &mut Ctx, axolotls: &mut Axolotls, event: &EntityDeath) {
    let near = axolotls.fought(event.entity.uuid);
    let Some(player) = event.killer.filter(|_| !near.is_empty()) else {
        return;
    };
    let close = |at: Vec3| {
        near.iter().any(|a| {
            (at.x - a[0]).abs() <= HELPS
                && (at.y - a[1]).abs() <= HELPS
                && (at.z - a[2]).abs() <= HELPS
        })
    };
    let done = feet(ctx, player).and_then(|at| {
        if close(at) {
            reward(ctx, player)?;
        }
        Ok(())
    });
    if let Err(e) = done {
        ctx.warn(format!("could not help the player: {e}"));
    }
}
