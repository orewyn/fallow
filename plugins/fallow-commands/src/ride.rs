//! `/ride`, with vanilla's messages.

use alloc::format;

use orewyn::Uuid;
use orewyn::cmd::Entity;
use orewyn::prelude::*;

use crate::teleport::called;

/// How far a vehicle can stand from its rider.
const REACH: f64 = 16.0;

/// Vanilla's answer when a rider cannot get on.
fn refused(rider: &str, vehicle: &str) -> Error {
    Error::from(format!("{rider} couldn't start riding {vehicle}"))
}

/// Whether `under` is `rider`, or rides it at any depth.
fn carries(ctx: &mut Ctx, rider: Uuid, under: Uuid) -> Result<bool, Error> {
    let mut under = Some(under);
    while let Some(uuid) = under {
        if uuid == rider {
            return Ok(true);
        }
        under = ctx.riding_any(uuid)?.and_then(|seating| seating.vehicle);
    }
    Ok(false)
}

/// How a message names the vehicle `uuid` of a rider at `near`: a mob, a cart or a boat by
/// its type.
// ponytail: a player or an item, which only a plugin can make a vehicle, is named by its UUID;
// name it once the SDK reads an entity by UUID.
fn vehicle_name(ctx: &mut Ctx, world: &str, near: Vec3, uuid: Uuid) -> Result<String, Error> {
    let world = ctx.world(world)?;
    let mobs = ctx.mobs_near(world, near, REACH)?;
    if let Some(mob) = mobs.into_iter().find(|mob| mob.uuid == uuid) {
        return Ok(format!("minecraft:{}", mob.kind));
    }
    let placed = ctx.placed_entities(world, near, REACH)?;
    Ok(match placed.into_iter().find(|p| p.uuid == uuid.0) {
        Some(found) => format!("minecraft:{}", found.kind),
        None => format!("{uuid}"),
    })
}

fn spectates(ctx: &mut Ctx, entity: &Entity) -> Result<bool, Error> {
    match entity.player {
        Some(player) => Ok(ctx.game_mode(player)? == GameMode::Spectator),
        None => Ok(false),
    }
}

/// `/ride ... mount`: puts `rider` on `vehicle`.
///
/// # Errors
///
/// When vanilla or the instance does not seat them, with vanilla's message.
pub fn mount(ctx: &mut Ctx, rider: &Entity, vehicle: &Entity) -> Result<Text, Error> {
    let name = called(ctx, rider)?;
    let id: Uuid = rider.uuid.parse()?;
    let seat = ctx.riding_any(id)?;
    if let Some((world, on)) = seat.as_ref().and_then(|s| Some((&s.world, s.vehicle?))) {
        let on = vehicle_name(ctx, world, rider.position, on)?;
        return Err(Error::from(format!("{name} is already riding {on}")));
    }
    if vehicle.player.is_some() {
        return Err(Error::from(String::from("Players can't be ridden")));
    }
    let under: Uuid = vehicle.uuid.parse()?;
    if carries(ctx, id, under)? {
        return Err(Error::from(String::from(
            "Can't mount entity on itself or any of its passengers",
        )));
    }
    let onto = called(ctx, vehicle)?;
    // Nothing has no seating: it went since the selector found it, or only just appeared.
    let (Some(seat), Some(other)) = (seat, ctx.riding_any(under)?) else {
        return Err(refused(&name, &onto));
    };
    if seat.world != other.world {
        return Err(Error::from(String::from(
            "Can't mount entity in different dimension",
        )));
    }
    if spectates(ctx, rider)? {
        return Err(refused(&name, &onto));
    }
    ctx.mount_any(&rider.uuid, &vehicle.uuid)?;
    Ok(text!("{name} started riding {onto}"))
}

/// `/ride ... dismount`: takes `rider` off what it rides.
///
/// # Errors
///
/// When it rides nothing, with vanilla's message.
pub fn dismount(ctx: &mut Ctx, rider: &Entity) -> Result<Text, Error> {
    let name = called(ctx, rider)?;
    let seat = ctx.riding_any(rider.uuid.parse()?)?;
    let Some((world, on)) = seat.and_then(|s| Some((s.world, s.vehicle?))) else {
        return Err(Error::from(format!("{name} is not riding any vehicle")));
    };
    let on = vehicle_name(ctx, &world, rider.position, on)?;
    ctx.dismount_any(&rider.uuid)?;
    Ok(text!("{name} stopped riding {on}"))
}
