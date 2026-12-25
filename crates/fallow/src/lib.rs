//! Vanilla features that a server runs without and a survival server wants.
//!
//! Start: it counts the server list requests and says so in the MOTD.
#![no_std]
#![forbid(unsafe_code)]

use orewyn::prelude::*;

/// The plugin. Its state lives in this struct; it must be `Default`.
#[orewyn::plugin]
struct Extension {
    pings: u32,
}

#[orewyn::handlers]
impl Extension {
    /// Every server list request asks the plugins for a MOTD.
    #[orewyn::on("orewyn:status/ping")]
    fn ping(&mut self, _ctx: &mut Ctx, _ev: &StatusPing) -> Decisions<StatusPing> {
        self.pings = self.pings.saturating_add(1);
        Decisions::new().set_motd(text!("Ping {}", self.pings).color("gold"))
    }
}
