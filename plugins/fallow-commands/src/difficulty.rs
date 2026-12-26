//! `/difficulty`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

/// How vanilla writes a difficulty in a message.
const fn title(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Peaceful => "Peaceful",
        Difficulty::Easy => "Easy",
        Difficulty::Normal => "Normal",
        Difficulty::Hard => "Hard",
    }
}

/// The answer of `/difficulty` without an argument, for the world `world`.
///
/// # Errors
///
/// When there is no such world.
pub fn ask_difficulty(ctx: &mut Ctx, world: &str) -> Result<Text, Error> {
    let handle = ctx.world(world)?;
    let now = ctx.difficulty(handle)?;
    Ok(text!("The difficulty is {}", title(now)))
}

/// `/difficulty <difficulty>` in the world `world`. A hardcore world stays hard.
///
/// # Errors
///
/// When there is no such world, or it has that difficulty already, with vanilla's message.
pub fn set_difficulty(ctx: &mut Ctx, world: &str, to: Difficulty) -> Result<Text, Error> {
    let handle = ctx.world(world)?;
    if ctx.difficulty(handle)? == to {
        let name = to.name();
        let message = format!("The difficulty did not change; it is already set to {name}");
        return Err(Error::from(message));
    }
    ctx.set_difficulty(handle, to)?;
    Ok(text!("The difficulty has been set to {}", title(to)))
}
