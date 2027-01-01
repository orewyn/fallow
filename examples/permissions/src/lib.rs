//! A permission plugin: `/permit <players> <names>` allows each name to the players, and denies a
//! name that starts with `-`. A permission lasts until the player leaves.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::format;

use orewyn::permissions::Permissions;
use orewyn::prelude::*;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct Permit;

#[orewyn::handlers]
impl Permit {
    /// A player who joins waits for this answer: the plugin has nothing to say of them yet.
    #[orewyn::on_world("orewyn:world/permissions-wanted")]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn wanted(&mut self, ctx: &mut Ctx, event: &WorldEvent) -> Result<(), Error> {
        ctx.set_permissions(event.player, &Permissions::new())
    }

    /// Sets all that this plugin says of the players
    #[orewyn::command("permit <who:players> <names:text>", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn permit(
        &mut self,
        ctx: &mut Ctx,
        _cmd: &Command,
        who: &[PlayerHandle],
        names: &str,
    ) -> Result<String, Error> {
        let mut permissions = Permissions::new();
        for name in names.split_whitespace() {
            match name.strip_prefix('-') {
                Some(denied) => permissions.deny(denied),
                None => permissions.allow(name),
            };
        }
        for player in who {
            ctx.set_permissions(*player, &permissions)?;
        }
        Ok(format!("Set {names}"))
    }
}
