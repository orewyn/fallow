//! `/teleport`, with vanilla's messages.

use alloc::format;

use orewyn::cmd::Entity;
use orewyn::prelude::*;

use crate::rotate::Turn;

/// How far out `x` and `z` can be, and `y`, as vanilla bounds them.
const BOUNDS: [f64; 2] = [30_000_000.0, 20_000_000.0];

/// Where `/teleport` puts its targets.
#[derive(Debug, Clone, Copy)]
pub enum Destination<'a> {
    /// A position in the world of the sender, and where to turn there when the command says.
    Place(Vec3, Option<Turn<'a>>),
    /// Where an entity stands, looking as it looks.
    Entity(&'a Entity),
}

/// How a message names an entity: a player by name, anything else by its type.
pub(crate) fn called(ctx: &mut Ctx, entity: &Entity) -> Result<String, Error> {
    match entity.player {
        Some(player) => ctx.player_name(player),
        None => Ok(entity.kind.clone()),
    }
}

/// Moves `targets` to `to`. `world` is the world of the sender. Without a new look, each
/// keeps its own.
///
/// # Errors
///
/// When the position is outside vanilla's bounds, or a handle is gone.
pub fn teleport(
    ctx: &mut Ctx,
    world: &str,
    targets: &[Entity],
    to: Destination<'_>,
) -> Result<Text, Error> {
    let (world, position, turn, label) = match to {
        Destination::Place(position, turn) => {
            let Vec3 { x, y, z } = position;
            let [flat, high] = BOUNDS;
            if x.abs() > flat || z.abs() > flat || y.abs() > high {
                return Err(Error::new("Invalid position for teleportation"));
            }
            let label = format!("{x:.6}, {y:.6}, {z:.6}");
            (world, position, turn, label)
        }
        Destination::Entity(entity) => {
            let turn = Some(Turn::To(entity.rotation));
            let label = called(ctx, entity)?;
            (entity.world.as_str(), entity.position, turn, label)
        }
    };
    let world = ctx.world(world)?;
    for target in targets {
        let look = turn.map(|turn| turn.from(ctx, position)).transpose()?;
        if let Some(player) = target.player {
            ctx.move_player_to(player, world, position)?;
            if let Some(look) = look {
                ctx.teleport(player, position, look)?;
            }
        } else {
            let look = look.unwrap_or(target.rotation);
            ctx.teleport_any(target.uuid, world, position, look)?;
        }
    }
    let subject = match targets {
        [one] => called(ctx, one)?,
        many => format!("{} entities", many.len()),
    };
    Ok(text!("Teleported {subject} to {label}"))
}
