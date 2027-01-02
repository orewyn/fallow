//! `/effect`, with vanilla's messages.

use alloc::format;

use orewyn::cmd::Entity;
use orewyn::prelude::*;
use orewyn::registry::TagRegistry;

use crate::common::{Said, full_id};
use crate::teleport::called;

/// The longest time that the command takes, in seconds.
const LONGEST: i32 = 1_000_000;

/// The effects that act at once, whose length counts in ticks.
const INSTANT: [&str; 3] = ["instant_health", "instant_damage", "saturation"];

/// An effect to give.
#[derive(Debug, Clone, Copy)]
pub struct NewEffect<'a> {
    /// Its name, with or without `minecraft:`, or an effect tag such as `#acme:bad`.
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

/// The effects that `named` means: itself, or those of the tag that it names.
fn meant(ctx: &Ctx, named: &str) -> Result<Vec<String>, Error> {
    let effects = match named.strip_prefix('#') {
        Some(tag) => ctx.registry_tag(TagRegistry::MobEffect, &full_id(tag))?,
        None => Vec::from([String::from(named)]),
    };
    if effects.is_empty() {
        return Err(Error::new("No effects were provided"));
    }
    Ok(effects.iter().map(|e| String::from(short(e))).collect())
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

/// Whether the type of `entity` never takes the effect.
fn immune(ctx: &Ctx, entity: &Entity, effect: &str) -> Result<bool, Error> {
    if short(&entity.kind) == "ender_dragon" {
        return Ok(true);
    }
    let tag = match effect {
        "regeneration" | "poison" | "wither" | "weakness" | "infested" | "oozing" => {
            format!("minecraft:immune_to_{effect}")
        }
        _ => return Ok(false),
    };
    ctx.registry_tagged(TagRegistry::EntityType, short(&entity.kind), &tag)
}

/// What the targets of one command came to.
#[derive(Default)]
struct Tally {
    /// How many effects were given or taken, over all targets.
    effects: usize,
    /// How many targets had any.
    changed: usize,
    /// The first target that had any.
    first: Option<usize>,
}

impl Tally {
    /// Runs `change`, which answers how many effects it changed, on each of `who`.
    fn of(
        ctx: &mut Ctx,
        who: &[Entity],
        mut change: impl FnMut(&mut Ctx, &Entity) -> Result<usize, Error>,
    ) -> Result<Self, Error> {
        let mut tally = Self::default();
        for (at, target) in who.iter().enumerate() {
            let count = change(ctx, target)?;
            if count > 0 {
                tally.effects += count;
                tally.changed += 1;
                tally.first.get_or_insert(at);
            }
        }
        Ok(tally)
    }

    /// How a success names whom it changed: the only one by name, more by their number.
    fn changed_ones(&self, ctx: &mut Ctx, who: &[Entity]) -> Result<String, Error> {
        match self.first.and_then(|at| who.get(at)) {
            Some(one) if self.changed == 1 => called(ctx, one),
            _ => Ok(format!("{} targets", self.changed)),
        }
    }
}

/// Gives `target` each of `effects` that it takes, and answers how many.
fn give_each(
    ctx: &mut Ctx,
    target: &Entity,
    effects: &[String],
    new: NewEffect<'_>,
) -> Result<usize, Error> {
    // Only players and mobs have effects.
    let Some(had) = ctx.effects_any(target.uuid)? else {
        return Ok(0);
    };
    let mut given = 0;
    for effect in effects {
        let duration = ticks(effect, new.seconds)?;
        let stronger = had.iter().any(|e| {
            let longer = e.duration == -1 || (duration != -1 && e.duration >= duration);
            e.name == *effect
                && (e.amplifier > new.amplifier || (e.amplifier == new.amplifier && longer))
        });
        if !stronger && !immune(ctx, target, effect)? {
            ctx.add_effect_any(target.uuid, effect, new.amplifier, duration, new.particles)?;
            given += 1;
        }
    }
    Ok(given)
}

/// `/effect give`. The number counts the effects that were given.
///
/// # Errors
///
/// When there is no such effect or tag, the time is out of range, or no target takes any of
/// the effects, with vanilla's message.
pub fn give_effect(ctx: &mut Ctx, who: &[Entity], new: NewEffect<'_>) -> Result<Said, Error> {
    let effects = meant(ctx, new.effect)?;
    let tally = Tally::of(ctx, who, |ctx, target| {
        give_each(ctx, target, &effects, new)
    })?;
    if tally.effects == 0 {
        let count = effects.len();
        let why = match who {
            [one] => format!(
                "{} is either immune to effects, or has something stronger",
                called(ctx, one)?
            ),
            many => format!(
                "{} targets are either immune to effects, or have something stronger",
                many.len()
            ),
        };
        return Err(Error::from(format!(
            "Unable to apply {count} effect(s) ({why})"
        )));
    }
    let to = tally.changed_ones(ctx, who)?;
    let given = tally.effects;
    let said = text!("Applied {given} effect(s) to {to}");
    Ok(Said::new(said, tally.effects))
}

/// Takes `only` of the effects, or all of them, off `target`, and answers how many it had.
fn take_each(ctx: &mut Ctx, target: &Entity, only: Option<&[String]>) -> Result<usize, Error> {
    let had = ctx.effects_any(target.uuid)?.unwrap_or_default();
    let Some(only) = only else {
        if !had.is_empty() {
            ctx.clear_effects_any(target.uuid)?;
        }
        return Ok(usize::from(!had.is_empty()));
    };
    let mut taken = 0;
    for effect in only {
        if had.iter().any(|e| e.name == *effect) {
            ctx.remove_effect_any(target.uuid, effect)?;
            taken += 1;
        }
    }
    Ok(taken)
}

/// `/effect clear`, of one effect, the effects of a tag, or all. The number counts the
/// effects that were taken, or the targets when all were.
///
/// # Errors
///
/// When there is no such tag, or no target had what was to be removed, with vanilla's
/// message.
pub fn take_effects(ctx: &mut Ctx, who: &[Entity], only: Option<&str>) -> Result<Said, Error> {
    let only = only.map(|named| meant(ctx, named)).transpose()?;
    let tally = Tally::of(ctx, who, |ctx, target| {
        take_each(ctx, target, only.as_deref())
    })?;
    if tally.effects == 0 {
        return Err(match (only, who) {
            (None, _) => Error::new("Target has no effects to remove"),
            (Some(_), [one]) => Error::from(format!(
                "{} doesn't have the requested effect(s)",
                called(ctx, one)?
            )),
            (Some(_), many) => Error::from(format!(
                "{} targets don't have the requested effect(s)",
                many.len()
            )),
        });
    }
    let from = tally.changed_ones(ctx, who)?;
    let taken = tally.effects;
    let said = match only {
        Some(_) => text!("Removed {taken} effect(s) from {from}"),
        None => text!("Removed every effect from {from}"),
    };
    Ok(Said::new(said, tally.effects))
}
