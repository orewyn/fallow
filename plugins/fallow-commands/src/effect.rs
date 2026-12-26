//! `/effect`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

/// The longest time that the command takes, in seconds.
const LONGEST: i32 = 1_000_000;

/// The effects that act at once, whose length counts in ticks.
const INSTANT: [&str; 3] = ["instant_health", "instant_damage", "saturation"];

/// An effect to give.
#[derive(Debug, Clone, Copy)]
pub struct NewEffect<'a> {
    /// Its name, with or without `minecraft:`.
    pub effect: &'a str,
    /// Seconds or `infinite`; vanilla's 30 seconds when `None`.
    pub seconds: Option<&'a str>,
    /// The level minus one.
    pub amplifier: u8,
    /// Whether its particles show.
    pub particles: bool,
}

fn short(effect: &str) -> &str {
    effect.strip_prefix("minecraft:").unwrap_or(effect)
}

/// Vanilla's ticks for the seconds of the command.
fn ticks(effect: &str, seconds: Option<&str>) -> Result<i32, Error> {
    let instant = INSTANT.contains(&effect);
    let Some(seconds) = seconds else {
        return Ok(if instant { 1 } else { 600 });
    };
    if seconds == "infinite" {
        return Ok(-1);
    }
    let number = seconds.parse::<i32>().ok();
    let number = number.filter(|s| (1..=LONGEST).contains(s));
    let Some(number) = number else {
        return Err(Error::from(format!(
            "The time is 1 to {LONGEST} or infinite"
        )));
    };
    Ok(if instant { number } else { number * 20 })
}

/// How a message names the players `who`.
fn named(ctx: &mut Ctx, who: &[PlayerHandle]) -> Result<String, Error> {
    match who {
        [one] => ctx.player_name(*one),
        many => Ok(format!("{} targets", many.len())),
    }
}

/// Whether what a player has of the effect is as strong as `amplifier` for `duration` ticks.
fn has_stronger(
    ctx: &mut Ctx,
    player: PlayerHandle,
    effect: &str,
    amplifier: u8,
    duration: i32,
) -> Result<bool, Error> {
    let had = ctx.effects(player)?;
    Ok(had.iter().any(|e| {
        let longer = e.duration == -1 || (duration != -1 && e.duration >= duration);
        e.name == effect && (e.amplifier > amplifier || (e.amplifier == amplifier && longer))
    }))
}

/// `/effect give`.
///
/// # Errors
///
/// When there is no such effect, the time is out of range, or every player has something as
/// strong already, with vanilla's message.
pub fn give_effect(ctx: &mut Ctx, who: &[PlayerHandle], new: NewEffect<'_>) -> Result<Text, Error> {
    let effect = short(new.effect);
    let duration = ticks(effect, new.seconds)?;
    let mut changed = Vec::new();
    for &player in who {
        if !has_stronger(ctx, player, effect, new.amplifier, duration)? {
            ctx.add_effect(player, effect, new.amplifier, duration, new.particles)?;
            changed.push(player);
        }
    }
    if changed.is_empty() {
        let why = String::from(
            "Unable to apply this effect (target is either immune to effects, or has \
             something stronger)",
        );
        return Err(Error::from(why));
    }
    let to = named(ctx, &changed)?;
    Ok(text!("Applied effect {effect} to {to}"))
}

/// Takes one effect or all from the player, and says whether there was one.
fn take(ctx: &mut Ctx, player: PlayerHandle, only: Option<&str>) -> Result<bool, Error> {
    let had = ctx.effects(player)?;
    if let Some(effect) = only {
        let found = had.iter().any(|e| e.name == effect);
        if found {
            ctx.remove_effect(player, effect)?;
        }
        return Ok(found);
    }
    if !had.is_empty() {
        ctx.clear_effects(player)?;
    }
    Ok(!had.is_empty())
}

/// `/effect clear`, of one effect or all.
///
/// # Errors
///
/// When no player had what was to be removed, with vanilla's message.
pub fn take_effects(
    ctx: &mut Ctx,
    who: &[PlayerHandle],
    only: Option<&str>,
) -> Result<Text, Error> {
    let only = only.map(short);
    let mut changed = Vec::new();
    for &player in who {
        if take(ctx, player, only)? {
            changed.push(player);
        }
    }
    if changed.is_empty() {
        let why = String::from(match only {
            Some(_) => "Target doesn't have the requested effect",
            None => "Target has no effects to remove",
        });
        return Err(Error::from(why));
    }
    let from = named(ctx, &changed)?;
    Ok(match only {
        Some(effect) => text!("Removed effect {effect} from {from}"),
        None => text!("Removed every effect from {from}"),
    })
}
