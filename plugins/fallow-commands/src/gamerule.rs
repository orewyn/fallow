//! `/gamerule`, with vanilla's messages.

use alloc::format;

use orewyn::chunks::game_rules::GameRule;
use orewyn::prelude::*;

fn rule(name: &str) -> Result<GameRule, Error> {
    GameRule::from_id(name).ok_or_else(|| Error::from(format!("Unknown game rule: {name}")))
}

/// The value of a game rule in the world `world` and the answer of `/gamerule <rule>`.
///
/// # Errors
///
/// When there is no such world or rule.
pub fn ask_game_rule(ctx: &mut Ctx, world: &str, name: &str) -> Result<(String, Text), Error> {
    let id = rule(name)?.id();
    let handle = ctx.world(world)?;
    let value = ctx.game_rule(handle, id)?;
    let answer = text!("Gamerule {id} is currently set to: {value}");
    Ok((value, answer))
}

/// `/gamerule <rule> <value>` in the world `world`.
///
/// # Errors
///
/// When there is no such world or rule, or the value does not fit it.
pub fn set_game_rule(ctx: &mut Ctx, world: &str, name: &str, value: &str) -> Result<Text, Error> {
    let id = rule(name)?.id();
    let handle = ctx.world(world)?;
    ctx.set_game_rule(handle, id, value)?;
    // The rule changes at the end of the tick, so reading it now gives the old value.
    Ok(text!("Gamerule {id} is now set to: {value}"))
}
