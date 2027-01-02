//! An anchor: no plugin teleports a player while it runs, the chorus fruit of `fallow:hunger`
//! included, and tells the player how long the fruit cools down.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::format;

use orewyn::prelude::*;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct Anchor;

#[orewyn::handlers]
impl Anchor {
    #[orewyn::on("orewyn:player/teleport")]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn keep(&mut self, ctx: &mut Ctx, event: &PlayerTeleport) -> Decisions<PlayerTeleport> {
        if event.cause != TeleportCause::Plugin {
            return Decisions::new();
        }
        if let Ok(left) = ctx.cooldown(event.player, "minecraft:chorus_fruit") {
            // Fails only for a player who left in this tick.
            let _ = ctx.tell(
                event.player,
                format!("Anchored. Chorus fruit cooldown: {left}"),
            );
        }
        Decisions::new().cancel()
    }
}
