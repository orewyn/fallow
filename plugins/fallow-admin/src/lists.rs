//! `/op`, `/deop` and `/whitelist`, with vanilla's words.
//!
//! Each change returns what the sender hears. An `Err` says why nothing changed.

use alloc::format;

use orewyn::Uuid;
use orewyn::prelude::*;

/// Makes a player an operator, of the level that the instance's config gives.
///
/// # Errors
///
/// When they are one already or a permission is missing.
pub fn op(ctx: &mut Ctx, id: Uuid, name: &str) -> Result<String, Error> {
    if ctx.operators()?.iter().any(|o| o.id == id) {
        return Err(Error::new(
            "Nothing changed. The player already is an operator",
        ));
    }
    ctx.add_operator(id, name, None)?;
    Ok(format!("Made {name} a server operator"))
}

/// Takes the operator status of the player of this name.
///
/// # Errors
///
/// When they are no operator or a permission is missing.
pub fn deop(ctx: &mut Ctx, name: &str) -> Result<String, Error> {
    let operators = ctx.operators()?;
    let found = operators
        .into_iter()
        .find(|o| o.name.eq_ignore_ascii_case(name));
    let Some(found) = found else {
        return Err(Error::new("Nothing changed. The player is not an operator"));
    };
    ctx.remove_operator(&found.name)?;
    Ok(format!("Made {} no longer a server operator", found.name))
}

/// Puts a player on the whitelist.
///
/// # Errors
///
/// When they are on it already or a permission is missing.
pub fn whitelist_add(ctx: &mut Ctx, id: Uuid, name: &str) -> Result<String, Error> {
    if ctx.whitelist()?.iter().any(|l| l.id == id) {
        return Err(Error::new("Player is already whitelisted"));
    }
    ctx.add_to_whitelist(id, name)?;
    Ok(format!("Added {name} to the whitelist"))
}

/// Takes the player of this name off the whitelist.
///
/// # Errors
///
/// When they are not on it or a permission is missing.
pub fn whitelist_remove(ctx: &mut Ctx, name: &str) -> Result<String, Error> {
    let listed = ctx.whitelist()?;
    let found = listed
        .into_iter()
        .find(|l| l.name.eq_ignore_ascii_case(name));
    let Some(found) = found else {
        return Err(Error::new("Player is not whitelisted"));
    };
    ctx.remove_from_whitelist(&found.name)?;
    Ok(format!("Removed {} from the whitelist", found.name))
}

/// Who is on the whitelist.
///
/// # Errors
///
/// When a permission is missing.
pub fn whitelist_list(ctx: &Ctx) -> Result<String, Error> {
    let names: Vec<String> = ctx.whitelist()?.into_iter().map(|l| l.name).collect();
    Ok(match names.len() {
        0 => String::from("There are no whitelisted players"),
        n => format!("There are {n} whitelisted player(s): {}", names.join(", ")),
    })
}

/// Turns the whitelist on or off, until the instance stops.
///
/// # Errors
///
/// When it is so already or a permission is missing.
pub fn whitelist_switch(ctx: &mut Ctx, on: bool) -> Result<String, Error> {
    let state = if on { "on" } else { "off" };
    if ctx.whitelist_on()? == on {
        return Err(Error::from(format!("Whitelist is already turned {state}")));
    }
    ctx.set_whitelist(on)?;
    Ok(format!("Whitelist is now turned {state}"))
}
