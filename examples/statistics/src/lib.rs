//! A plugin that takes the counting of Fallow and not the plugin
//! `fallow:statistics`: a parkour course that counts the jumps and distances of
//! who runs it, and nothing else. `/course` starts a run, and
//! `/stat <kind> <name>` tells a statistic.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::collections::BTreeSet;
use alloc::format;

use fallow_statistics::Counter;
use orewyn::prelude::*;

/// The kinds of statistic that `/stat` knows.
const KINDS: [StatKind; 9] = [
    StatKind::Mined,
    StatKind::Crafted,
    StatKind::Used,
    StatKind::Broken,
    StatKind::PickedUp,
    StatKind::Dropped,
    StatKind::Killed,
    StatKind::KilledBy,
    StatKind::Custom,
];

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct Parkour {
    counter: Counter,
    running: BTreeSet<PlayerHandle>,
}

#[orewyn::handlers]
#[expect(clippy::unused_self, reason = "a handler is a method of its plugin")]
impl Parkour {
    #[orewyn::command("course")]
    fn course(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let Some(player) = cmd.sender else {
            return Ok(());
        };
        self.running.insert(player);
        ctx.tell(player, "Run!")
    }

    #[orewyn::react("orewyn:player/move")]
    fn moved(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerMove>) {
        if self.running.contains(&r.event.player) {
            // Only a player who left in this tick can fail it.
            let _ = self.counter.moved(ctx, r.world, r.event);
        }
    }

    /// The moves of all runners, counted with one call of each kind.
    #[orewyn::tick]
    fn count(&mut self, ctx: &mut Ctx) {
        // Only a player who left in this tick can fail it.
        let _ = self.counter.write_moves(ctx);
    }

    #[orewyn::react("orewyn:player/quit")]
    fn quit(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerQuit>) {
        let _ = self.counter.leaving(ctx, r.event.player);
    }

    #[orewyn::on_world("orewyn:world/player-left")]
    fn left(&mut self, _: &mut Ctx, event: &WorldEvent) {
        if event.other_world.is_empty() {
            self.running.remove(&event.player);
            self.counter.left(event.player);
        }
    }

    #[orewyn::command("stat <kind:word> <name:word>")]
    fn stat(&mut self, ctx: &mut Ctx, cmd: &Command, kind: &str, name: &str) -> Result<(), Error> {
        let Some(player) = cmd.sender else {
            return Ok(());
        };
        let Some(&kind) = KINDS.iter().find(|k| k.name() == kind) else {
            return ctx.tell(player, "No such kind.");
        };
        let value = ctx.statistic(player, kind, name)?;
        ctx.tell(player, format!("{} {name} {value}", kind.name()))
    }
}
