//! `/kick`, `/ban`, `/ban-ip`, `/banlist`, `/pardon` and `/pardon-ip`, with vanilla's words.
//!
//! Each change returns what the sender hears. An `Err` says why nothing changed.

use alloc::format;
use core::net::IpAddr;

use orewyn::Uuid;
use orewyn::access::Ban;
use orewyn::prelude::*;

/// Vanilla's reason when `/ban` and `/ban-ip` are given none.
const BANNED: &str = "Banned by an operator.";

/// Vanilla's reason when `/kick` is given none.
const KICKED: &str = "Kicked by an operator";

fn how<'a>(source: &'a str, reason: Option<&'a str>) -> Ban<'a> {
    Ban {
        reason: reason.unwrap_or(BANNED),
        source,
        expires: "",
    }
}

/// Disconnects a player who is online.
///
/// # Errors
///
/// When the player is gone or a permission is missing.
pub fn kick(ctx: &mut Ctx, player: PlayerHandle, reason: Option<&str>) -> Result<String, Error> {
    let name = ctx.player_name(player)?;
    let reason = reason.unwrap_or(KICKED);
    ctx.kick(player, reason)?;
    Ok(format!("Kicked {name}: {reason}"))
}

/// Bans a player, online or not. `source` says who did it.
///
/// # Errors
///
/// When the player is banned already or a permission is missing.
pub fn ban(
    ctx: &mut Ctx,
    id: Uuid,
    name: &str,
    source: &str,
    reason: Option<&str>,
) -> Result<String, Error> {
    if ctx.banned_players()?.iter().any(|b| b.id == id) {
        return Err(Error::new("Nothing changed. The player is already banned"));
    }
    let how = how(source, reason);
    ctx.add_ban(id, name, &how)?;
    Ok(format!("Banned {name}: {}", how.reason))
}

/// Bans an address, or that of the player online with the name `target`.
///
/// # Errors
///
/// When `target` is no address or player online, the address is banned already or a permission is missing.
pub fn ban_ip(
    ctx: &mut Ctx,
    target: &str,
    source: &str,
    reason: Option<&str>,
) -> Result<String, Error> {
    let ip = match target.parse::<IpAddr>() {
        Ok(ip) => Some(ip),
        Err(_) => ctx.player_address(target)?.and_then(|a| a.parse().ok()),
    };
    let Some(ip) = ip else {
        return Err(Error::new("Invalid IP address or unknown player"));
    };
    let banned = ctx.banned_addresses()?;
    if banned.iter().any(|b| b.address.parse() == Ok(ip)) {
        return Err(Error::new("Nothing changed. That IP is already banned"));
    }
    let how = how(source, reason);
    ctx.add_address_ban(&ip.to_string(), &how)?;
    Ok(format!("Banned IP {ip}: {}", how.reason))
}

/// Which bans `/banlist` shows: `players`, `ips` or both.
///
/// # Errors
///
/// When a permission is missing.
pub fn banlist(ctx: &Ctx, which: Option<&str>) -> Result<Vec<String>, Error> {
    let mut lines = Vec::new();
    if which != Some("ips") {
        for b in ctx.banned_players()? {
            lines.push(format!(
                "{} was banned by {}: {}",
                b.name, b.source, b.reason
            ));
        }
    }
    if which != Some("players") {
        for b in ctx.banned_addresses()? {
            let address = b.address;
            lines.push(format!(
                "{address} was banned by {}: {}",
                b.source, b.reason
            ));
        }
    }
    let count = match lines.len() {
        0 => String::from("There are no bans"),
        n => format!("There are {n} ban(s):"),
    };
    lines.insert(0, count);
    Ok(lines)
}

/// Lifts the ban of the player of this name.
///
/// # Errors
///
/// When they are not banned or a permission is missing.
pub fn pardon(ctx: &mut Ctx, name: &str) -> Result<String, Error> {
    let banned = ctx.banned_players()?;
    let found = banned
        .into_iter()
        .find(|b| b.name.eq_ignore_ascii_case(name));
    let Some(found) = found else {
        return Err(Error::new("Nothing changed. The player isn't banned"));
    };
    ctx.remove_ban(&found.name)?;
    Ok(format!("Unbanned {}", found.name))
}

/// Lifts the ban of an address.
///
/// # Errors
///
/// When it is no address, it is not banned or a permission is missing.
pub fn pardon_ip(ctx: &mut Ctx, address: &str) -> Result<String, Error> {
    let ip: IpAddr = address
        .parse()
        .map_err(|_| Error::new("Invalid IP address"))?;
    let banned = ctx.banned_addresses()?;
    if !banned.iter().any(|b| b.address.parse() == Ok(ip)) {
        return Err(Error::new("Nothing changed. That IP isn't banned"));
    }
    ctx.remove_address_ban(address)?;
    Ok(format!("Unbanned IP {address}"))
}
