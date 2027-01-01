//! `/kick`, `/ban`, `/ban-ip`, `/banlist`, `/pardon` and `/pardon-ip`.

use fallow_admin::{ban, ban_ip, banlist, kick, pardon, pardon_ip};
use orewyn::cmd::Profile;
use orewyn::prelude::*;

use super::source;

/// `/kick`.
#[orewyn::plugin(id = "fallow:commands/kick")]
pub(crate) struct KickCommand;

#[orewyn::handlers(id = "fallow:commands/kick")]
impl KickCommand {
    /// Disconnects players
    #[orewyn::command("kick <targets:players> [reason:message]", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn kick(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        targets: &[PlayerHandle],
        reason: Option<&str>,
    ) -> Result<(), Error> {
        for &player in targets {
            let said = kick(ctx, player, reason)?;
            cmd.succeed(ctx, said);
        }
        Ok(())
    }
}

/// `/ban`.
#[orewyn::plugin(id = "fallow:commands/ban")]
pub(crate) struct BanCommand;

#[orewyn::handlers(id = "fallow:commands/ban")]
impl BanCommand {
    /// Bans players
    #[orewyn::command("ban <targets:offline_player> [reason:message]", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn ban(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: Profile,
        reason: Option<&str>,
    ) -> Result<(), Error> {
        let source = source(ctx, cmd)?;
        let said = ban(ctx, who.uuid, &who.name, &source, reason)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `/ban-ip`.
#[orewyn::plugin(id = "fallow:commands/ban-ip")]
pub(crate) struct BanIpCommand;

#[orewyn::handlers(id = "fallow:commands/ban-ip")]
impl BanIpCommand {
    /// Bans an address
    #[orewyn::command("ban-ip <target:word> [reason:message]", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn ban_ip(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: &str,
        reason: Option<&str>,
    ) -> Result<(), Error> {
        let source = source(ctx, cmd)?;
        let said = ban_ip(ctx, target, &source, reason)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `/banlist`.
#[orewyn::plugin(id = "fallow:commands/banlist")]
pub(crate) struct BanListCommand;

#[orewyn::handlers(id = "fallow:commands/banlist")]
impl BanListCommand {
    /// Shows the bans
    #[orewyn::command("banlist [list:players|ips]", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn banlist(&mut self, ctx: &mut Ctx, cmd: &Command, list: Option<&str>) -> Result<(), Error> {
        for line in banlist(ctx, list)? {
            cmd.reply(ctx, line);
        }
        Ok(())
    }
}

/// `/pardon`.
#[orewyn::plugin(id = "fallow:commands/pardon")]
pub(crate) struct PardonCommand;

#[orewyn::handlers(id = "fallow:commands/pardon")]
impl PardonCommand {
    /// Lifts the ban of a player
    #[orewyn::command("pardon <name:offline_player>", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn pardon(&mut self, ctx: &mut Ctx, cmd: &Command, who: Profile) -> Result<(), Error> {
        let said = pardon(ctx, &who.name)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `/pardon-ip`.
#[orewyn::plugin(id = "fallow:commands/pardon-ip")]
pub(crate) struct PardonIpCommand;

#[orewyn::handlers(id = "fallow:commands/pardon-ip")]
impl PardonIpCommand {
    /// Lifts the ban of an address
    #[orewyn::command("pardon-ip <address:word>", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn pardon_ip(&mut self, ctx: &mut Ctx, cmd: &Command, address: &str) -> Result<(), Error> {
        let said = pardon_ip(ctx, address)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}
