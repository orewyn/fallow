//! `/waypoint`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

use crate::common::{COLORS, full_id};

/// The colours of [`COLORS`], as `0xRRGGBB`.
const VALUES: [u32; 16] = [
    0x00_0000, 0x00_00aa, 0x00_aa00, 0x00_aaaa, 0xaa_0000, 0xaa_00aa, 0xff_aa00, 0xaa_aaaa,
    0x55_5555, 0x55_55ff, 0x55_ff55, 0x55_ffff, 0xff_5555, 0xff_55ff, 0xff_ff55, 0xff_ffff,
];

/// The style that a waypoint has by itself.
const DEFAULT_STYLE: &str = "minecraft:default";

/// What `/waypoint modify` changes.
#[derive(Debug, Clone, Copy)]
pub enum WaypointChange<'a> {
    /// `color <name>`.
    Color(&'a str),
    /// `color hex <digits>`.
    Hex(&'a str),
    /// `color reset`.
    ResetColor,
    /// `style set <id>`.
    Style(&'a str),
    /// `style reset`.
    ResetStyle,
}

/// Vanilla's hex colour: three or six digits, without `#`.
fn hex(word: &str) -> Result<u32, Error> {
    let value = u32::from_str_radix(word, 16)
        .ok()
        .filter(|_| word.bytes().all(|b| b.is_ascii_hexdigit()));
    match (word.len(), value) {
        (6, Some(v)) => Ok(v),
        // Each digit counts twice.
        (3, Some(v)) => Ok(((v & 0xf00) << 8 | (v & 0x0f0) << 4 | (v & 0x00f)) * 17),
        _ => Err(Error::from(format!("Invalid hex color code '{word}'"))),
    }
}

/// `/waypoint modify <player> ...`: changes what the locator bar of others shows of
/// `player`.
///
/// # Errors
///
/// When the colour or the style is not valid, or the handle is stale.
pub fn change_waypoint(
    ctx: &mut Ctx,
    player: PlayerHandle,
    change: WaypointChange<'_>,
) -> Result<Text, Error> {
    let mut icon = ctx.waypoint(player)?;
    let said = match change {
        WaypointChange::Color(name) => {
            let at = COLORS.iter().position(|c| *c == name);
            icon.color = at.and_then(|at| VALUES.get(at)).copied();
            format!("Waypoint color is now {name}")
        }
        WaypointChange::Hex(word) => {
            let color = hex(word)?;
            icon.color = Some(color);
            format!("Waypoint color is now {color:06X}")
        }
        WaypointChange::ResetColor => {
            icon.color = None;
            String::from("Reset waypoint color")
        }
        WaypointChange::Style(style) => {
            icon.style = full_id(style);
            String::from("Waypoint style changed")
        }
        WaypointChange::ResetStyle => {
            icon.style = String::from(DEFAULT_STYLE);
            String::from("Waypoint style changed")
        }
    };
    ctx.set_waypoint(player, icon.color, &icon.style)?;
    Ok(Text::plain(said))
}

/// `/waypoint list`: the players of the world `world` that are on the locator bar.
///
/// # Errors
///
/// When a permission is missing.
pub fn list_waypoints(ctx: &mut Ctx, world: &str) -> Result<Text, Error> {
    let handle = ctx.world(world)?;
    let mut names = Vec::new();
    for (player, _) in ctx.waypoints()? {
        if ctx.world_of(player)? == handle {
            names.push(ctx.player_name(player)?);
        }
    }
    names.sort();
    Ok(Text::plain(if names.is_empty() {
        format!("No waypoints in {world}")
    } else {
        let count = names.len();
        format!("{count} waypoint(s) in {world}: {}", names.join(", "))
    }))
}
