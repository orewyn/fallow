//! `/experience` and `/xp`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

/// What `/experience` counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExperienceUnit {
    /// Experience points.
    Points,
    /// Whole levels.
    Levels,
}

impl ExperienceUnit {
    /// The unit that the word of a command names; points when it names none.
    #[must_use]
    pub fn of(word: Option<&str>) -> Self {
        match word {
            Some("levels") => Self::Levels,
            _ => Self::Points,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Points => "points",
            Self::Levels => "levels",
        }
    }
}

/// The points from `level` to the next, as vanilla counts them.
fn needed(level: u32) -> u32 {
    match level {
        30.. => (level - 30).saturating_mul(9).saturating_add(112),
        15..30 => 37 + (level - 15) * 5,
        _ => 7 + level * 2,
    }
}

/// The level and part of the next level after `points` are lost, as in vanilla.
#[allow(
    clippy::cast_precision_loss,
    reason = "vanilla counts the bar in floats"
)]
fn take(mut level: u32, mut progress: f32, points: u32) -> (u32, f32) {
    progress -= points as f32 / needed(level) as f32;
    // Bounded: each step takes a level or ends at level 0.
    while progress < 0.0 {
        if level == 0 {
            return (0, 0.0);
        }
        let short = progress * needed(level) as f32;
        level -= 1;
        progress = 1.0 + short / needed(level) as f32;
    }
    (level, progress)
}

/// Sets the bar. The progress stays below a full bar.
fn show(ctx: &mut Ctx, player: PlayerHandle, level: u32, progress: f32) -> Result<(), Error> {
    ctx.set_level(player, level)?;
    ctx.set_progress(player, progress.clamp(0.0, 1.0_f32.next_down()))
}

fn add_one(
    ctx: &mut Ctx,
    player: PlayerHandle,
    amount: i32,
    unit: ExperienceUnit,
) -> Result<(), Error> {
    let size = amount.unsigned_abs();
    if unit == ExperienceUnit::Points && amount >= 0 {
        return ctx.give_experience(player, size);
    }
    let now = ctx.vitals(player)?;
    let (level, progress) = match unit {
        ExperienceUnit::Points => take(now.level, now.progress, size),
        ExperienceUnit::Levels if amount >= 0 => (now.level.saturating_add(size), now.progress),
        ExperienceUnit::Levels => now
            .level
            .checked_sub(size)
            .map_or((0, 0.0), |level| (level, now.progress)),
    };
    show(ctx, player, level, progress)
}

/// The answer of `add` and `set`, whose words differ only in their start and middle.
fn changed(
    ctx: &mut Ctx,
    who: &[PlayerHandle],
    (did, to): (&str, &str),
    amount: i64,
    unit: ExperienceUnit,
) -> Result<Text, Error> {
    let name = match who {
        [one] => ctx.player_name(*one)?,
        many => format!("{} players", many.len()),
    };
    let unit = unit.name();
    Ok(text!("{did} {amount} experience {unit} {to} {name}"))
}

/// `/experience add`: gives the players points or levels, or takes them when `amount` is
/// negative.
///
/// # Errors
///
/// When there is no player, or a handle is gone.
pub fn add_experience(
    ctx: &mut Ctx,
    who: &[PlayerHandle],
    amount: i32,
    unit: ExperienceUnit,
) -> Result<Text, Error> {
    if who.is_empty() {
        return Err(Error::from(String::from("No player was found")));
    }
    for &player in who {
        add_one(ctx, player, amount, unit)?;
    }
    changed(ctx, who, ("Gave", "to"), amount.into(), unit)
}

/// Sets the points of the level, or says that the level does not hold them.
#[allow(
    clippy::cast_precision_loss,
    reason = "vanilla counts the bar in floats"
)]
fn set_points(ctx: &mut Ctx, player: PlayerHandle, points: u32) -> Result<bool, Error> {
    let most = needed(ctx.vitals(player)?.level);
    if points >= most {
        return Ok(false);
    }
    let full = (most as f32 - 1.0) / most as f32;
    ctx.set_progress(player, (points as f32 / most as f32).min(full))?;
    Ok(true)
}

/// `/experience set`: sets the level, or the points of the level that each player has.
///
/// A player whose level does not hold the points is left out of the answer and of its count.
///
/// # Errors
///
/// When there is no player, a handle is gone, or no player's level holds the points.
pub fn set_experience(
    ctx: &mut Ctx,
    who: &[PlayerHandle],
    amount: u32,
    unit: ExperienceUnit,
) -> Result<(usize, Text), Error> {
    let mut set = Vec::new();
    for &player in who {
        let done = match unit {
            ExperienceUnit::Points => set_points(ctx, player, amount)?,
            ExperienceUnit::Levels => {
                ctx.set_level(player, amount)?;
                true
            }
        };
        if done {
            set.push(player);
        }
    }
    if set.is_empty() {
        return Err(Error::from(String::from(match unit {
            ExperienceUnit::Points if !who.is_empty() => {
                "Cannot set experience points above the maximum points for the player's current \
                 level"
            }
            _ => "No player was found",
        })));
    }
    let said = changed(ctx, &set, ("Set", "on"), amount.into(), unit)?;
    Ok((set.len(), said))
}

/// `/experience query`: the level of the player, or the points of that level, and the number.
///
/// # Errors
///
/// When the player is gone.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "vanilla rounds the float bar down, and it is not negative"
)]
pub fn ask_experience(
    ctx: &mut Ctx,
    player: PlayerHandle,
    unit: ExperienceUnit,
) -> Result<(u32, Text), Error> {
    let now = ctx.vitals(player)?;
    let value = match unit {
        ExperienceUnit::Points => (now.progress * needed(now.level) as f32) as u32,
        ExperienceUnit::Levels => now.level,
    };
    let name = ctx.player_name(player)?;
    let unit = unit.name();
    Ok((value, text!("{name} has {value} experience {unit}")))
}
