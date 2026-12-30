//! Beds, respawn anchors and the night that is skipped, as Orewyn runs them.

mod anchor;
mod beds;
mod monsters;
mod night;

use alloc::collections::BTreeMap;

use orewyn::prelude::*;

/// Who is in which world, and who lies down since when.
#[derive(Default)]
pub struct Sleep {
    players: BTreeMap<PlayerHandle, String>,
    /// The tick at which each sleeper lay down.
    since: BTreeMap<PlayerHandle, u64>,
    /// The players and sleepers that each world was last told of.
    told: BTreeMap<String, (u32, u32)>,
}

impl Sleep {
    /// A player entered a world.
    pub fn entered(&mut self, player: PlayerHandle, world: &str) {
        self.players.insert(player, world.to_string());
    }

    /// A player left the instance.
    pub fn left(&mut self, player: PlayerHandle) {
        self.players.remove(&player);
        self.since.remove(&player);
    }
}

/// A line of vanilla above the hotbar, which the client says in its own language.
fn say(ctx: &mut Ctx, player: PlayerHandle, key: &str) {
    say_with(ctx, player, key, &[]);
}

fn say_with(ctx: &mut Ctx, player: PlayerHandle, key: &str, numbers: &[u32]) {
    let numbers = numbers.iter().map(|n| Text::plain(n.to_string()));
    if let Err(e) = ctx.action_bar(player, Text::translate(key, numbers)) {
        ctx.warn(format!("could not tell a player: {e}"));
    }
}

fn report(ctx: &mut Ctx, done: Result<(), Error>) {
    if let Err(e) = done {
        ctx.warn(format!("could not run sleep: {e}"));
    }
}
