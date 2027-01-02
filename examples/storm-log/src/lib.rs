//! A storm log: tells every player what brought each bolt of lightning down. It hears only the
//! bolts that came down, not those that a plugin cancelled.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::format;

use orewyn::prelude::*;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct StormLog;

#[orewyn::handlers]
impl StormLog {
    #[orewyn::react("orewyn:world/lightning-strike")]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn struck(&mut self, ctx: &mut Ctx, bolt: &Reaction<LightningStrike>) {
        let cause = match bolt.event.cause {
            LightningCause::Weather => "weather",
            LightningCause::Channeling => "channeling",
            LightningCause::Command => "command",
            _ => "unknown",
        };
        if let Err(e) = ctx.send_message_for_all(format!("a bolt of {cause}")) {
            ctx.warn(format!("could not log a bolt: {e}"));
        }
    }
}
