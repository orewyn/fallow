//! `/teleport`, with vanilla's messages. It moves players only.

use alloc::format;

use orewyn::cmd::Entity;
use orewyn::prelude::*;

/// Where `/teleport` puts its targets.
#[derive(Debug, Clone, Copy)]
pub enum Destination<'a> {
    /// A position in the world of the sender, with the look when the command gives one.
    Place(Vec3, Option<Rotation>),
    /// Where an entity stands.
    Entity(&'a Entity),
}

/// How a message names an entity: a player by name, anything else by its type.
pub(crate) fn called(ctx: &mut Ctx, entity: &Entity) -> Result<String, Error> {
    match entity.player {
        Some(player) => ctx.player_name(player),
        None => Ok(entity.kind.clone()),
    }
}

/// Moves the players of `targets` to `to`. `world` is the world of the sender.
///
/// # Errors
///
/// When a target is no player, or a handle is gone.
pub fn teleport(
    ctx: &mut Ctx,
    world: &str,
    targets: &[Entity],
    to: Destination<'_>,
) -> Result<Text, Error> {
    let players = targets
        .iter()
        .map(|t| t.player)
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| Error::from(String::from("Only players can be moved")))?;
    let (world, position, look, label) = match to {
        Destination::Place(position, look) => {
            let Vec3 { x, y, z } = position;
            let label = format!("{x:.6}, {y:.6}, {z:.6}");
            (ctx.world(world)?, position, look, label)
        }
        Destination::Entity(entity) => {
            let there = match entity.player {
                Some(player) => ctx.world_of(player)?,
                None => ctx.world(world)?,
            };
            (there, entity.position, None, called(ctx, entity)?)
        }
    };
    for &player in &players {
        ctx.move_player_to(player, world, position)?;
        if let Some(look) = look {
            ctx.teleport(player, position, look)?;
        }
    }
    let subject = match targets {
        [one] => called(ctx, one)?,
        many => format!("{} entities", many.len()),
    };
    Ok(text!("Teleported {subject} to {label}"))
}
