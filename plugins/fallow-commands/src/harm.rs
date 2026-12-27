//! `/kill` and `/damage`, with vanilla's messages.

use alloc::format;

use orewyn::cmd::Entity;
use orewyn::prelude::*;
use orewyn::vanilla_data;

use crate::teleport::called;

/// The damage types that hurt a player who cannot be hurt otherwise.
const BYPASSES: [&str; 2] = ["out_of_world", "generic_kill"];

/// The most that the instance takes as one hit, more than any health.
const MOST: f32 = 1024.0;

/// Where the damage of `/damage` comes from.
#[derive(Debug, Clone, Copy)]
pub enum DamageFrom<'a> {
    /// From nowhere.
    Nowhere,
    /// From a point, as `damage ... at` says.
    Place([f64; 3]),
    /// By the entity that touches the target, and the one that caused it, as
    /// `damage ... by ... from` says. Without a cause, the first is also the cause.
    Entity(&'a Entity, Option<&'a Entity>),
}

/// `/kill`: kills players and mobs, and removes anything else.
///
/// # Errors
///
/// When there is no target, or a handle is gone.
pub fn kill(ctx: &mut Ctx, targets: &[Entity]) -> Result<Text, Error> {
    for target in targets {
        ctx.kill_any(&target.uuid)?;
    }
    match targets {
        [] => Err(Error::from(String::from("No entity was found"))),
        [one] => {
            let name = called(ctx, one)?;
            Ok(text!("Killed {name}"))
        }
        many => {
            let count = many.len();
            Ok(text!("Killed {count} entities"))
        }
    }
}

/// Whether the target is a player whose game mode keeps this damage away.
fn spared(ctx: &mut Ctx, target: &Entity, kind: &str) -> Result<bool, Error> {
    let Some(player) = target.player else {
        return Ok(false);
    };
    let mode = ctx.game_mode(player)?;
    let safe = matches!(mode, GameMode::Creative | GameMode::Spectator);
    Ok(safe && !BYPASSES.contains(&kind))
}

/// `/damage`: hurts the target by `amount` of a damage type, as any hurt: armour and effects
/// lower it.
///
/// # Errors
///
/// When there is no such damage type, or the target cannot be hurt, with vanilla's message.
pub fn damage(
    ctx: &mut Ctx,
    target: &Entity,
    amount: f32,
    kind: &str,
    from: DamageFrom<'_>,
) -> Result<Text, Error> {
    let kind = kind.strip_prefix("minecraft:").unwrap_or(kind);
    if vanilla_data::size(&format!("data/minecraft/damage_type/{kind}.json")).is_err() {
        return Err(Error::from(format!(
            "Can't find element 'minecraft:{kind}' of type 'minecraft:damage_type'"
        )));
    }
    if amount <= 0.0 || spared(ctx, target, kind)? {
        return Err(Error::from(String::from(
            "Target is invulnerable to the given damage type",
        )));
    }
    let (uuid, hit) = (&target.uuid, amount.min(MOST));
    match from {
        DamageFrom::Nowhere => ctx.damage_any(uuid, kind, hit)?,
        DamageFrom::Place(at) => ctx.damage_any_at(uuid, kind, hit, at)?,
        DamageFrom::Entity(by, cause) => {
            let cause = cause.map(|c| c.uuid.as_str());
            ctx.damage_any_by(uuid, kind, hit, &by.uuid, cause)?;
        }
    }
    let name = called(ctx, target)?;
    Ok(text!("Applied {amount:?} damage to {name}"))
}
