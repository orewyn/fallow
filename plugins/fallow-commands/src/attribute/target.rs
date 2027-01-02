//! The attributes of the entity that a command names: a player by handle, so that it needs
//! no tick to be seen, and a mob by UUID.

use orewyn::cmd::Entity;
use orewyn::players::AttributeModifier;
use orewyn::prelude::*;

pub(super) fn base(ctx: &mut Ctx, entity: &Entity, name: &str) -> Result<f64, Error> {
    match entity.player {
        Some(player) => ctx.attribute(player, name),
        None => ctx.attribute_any(entity.uuid, name),
    }
}

/// The value with everything on it: modifiers, items and effects.
pub(super) fn value(ctx: &mut Ctx, entity: &Entity, name: &str) -> Result<f64, Error> {
    match entity.player {
        Some(player) => ctx.attribute_value(player, name),
        None => ctx.attribute_value_any(entity.uuid, name),
    }
}

pub(super) fn modifiers(
    ctx: &mut Ctx,
    entity: &Entity,
    name: &str,
) -> Result<Vec<AttributeModifier>, Error> {
    match entity.player {
        Some(player) => ctx.attribute_modifiers(player, name),
        None => ctx.attribute_modifiers_any(entity.uuid, name),
    }
}

/// Sets the base value, or gives the vanilla one again with `None`.
pub(super) fn set_base(
    ctx: &mut Ctx,
    entity: &Entity,
    name: &str,
    value: Option<f64>,
) -> Result<(), Error> {
    match (entity.player, value) {
        (Some(player), Some(value)) => ctx.set_attribute(player, name, value),
        (Some(player), None) => ctx.reset_attribute(player, name),
        (None, Some(value)) => ctx.set_attribute_any(entity.uuid, name, value),
        (None, None) => ctx.reset_attribute_any(entity.uuid, name),
    }
}

pub(super) fn add(
    ctx: &mut Ctx,
    entity: &Entity,
    name: &str,
    modifier: &AttributeModifier,
) -> Result<(), Error> {
    match entity.player {
        Some(player) => ctx.add_attribute_modifier(player, name, modifier),
        None => ctx.add_attribute_modifier_any(entity.uuid, name, modifier),
    }
}

pub(super) fn remove(ctx: &mut Ctx, entity: &Entity, name: &str, id: &str) -> Result<(), Error> {
    match entity.player {
        Some(player) => ctx.remove_attribute_modifier(player, name, id),
        None => ctx.remove_attribute_modifier_any(entity.uuid, name, id),
    }
}
