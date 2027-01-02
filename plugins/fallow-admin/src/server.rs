//! `/stop`, `/save-off`, `/save-on` and `/setidletimeout`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

/// `/stop`: stops the instance, which saves on the way.
///
/// # Errors
///
/// When a permission is missing.
pub fn stop(ctx: &mut Ctx) -> Result<Text, Error> {
    ctx.stop_instance()?;
    Ok(text!("Stopping the server"))
}

/// `/save-on` and `/save-off`: turns the saving between ticks on or off.
///
/// # Errors
///
/// When it is that way already, or a permission is missing.
pub fn switch_saving(ctx: &mut Ctx, on: bool) -> Result<Text, Error> {
    if ctx.autosave()? == on {
        let state = if on { "on" } else { "off" };
        return Err(Error::from(format!("Saving is already turned {state}")));
    }
    ctx.set_autosave(on)?;
    let now = if on { "enabled" } else { "disabled" };
    Ok(text!("Automatic saving is now {now}"))
}

/// `/setidletimeout`: kicks players who are idle for `minutes`. 0 kicks none.
///
/// # Errors
///
/// When the instance is a game instance of a cluster, or a permission is missing.
pub fn set_idle_timeout(ctx: &mut Ctx, minutes: u32) -> Result<Text, Error> {
    ctx.set_idle_timeout(minutes)?;
    Ok(if minutes == 0 {
        text!("The player idle timeout is now disabled")
    } else {
        text!("The player idle timeout is now {minutes} minute(s)")
    })
}
