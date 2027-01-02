//! The counters that need to know what came before: moves and time.
//!
//! Each host call costs the tick some time, so a move makes none of its own: the
//! moves of a tick are kept, and [`Counter::tick`] counts them together, with one
//! look at the blocks of each world.

use alloc::collections::BTreeMap;

use orewyn::prelude::*;

use crate::custom;
use crate::moves::Moves;

#[derive(Debug, Default)]
struct Body {
    /// Where the player last was; `None` until the next move says.
    at: Option<[f64; 3]>,
    on_ground: bool,
    asleep: bool,
    /// As last asked: a player who left has none to ask for.
    stance: Stance,
    /// About to leave: nothing waits for a tick any more.
    leaving: bool,
}

/// What a plugin keeps to count the time and the moves of its players.
#[derive(Debug, Default)]
pub struct Counter {
    players: BTreeMap<PlayerHandle, Body>,
    moves: Moves,
}

impl Counter {
    /// Counts one tick of each player that is online, with where it stands, and
    /// the moves that [`Counter::moved`] kept. Call it once each tick. The time
    /// since rest starts again when a player lies down in a bed, and stands still
    /// until they get up. Needs `host:blocks/read`, `host:clients/read`,
    /// `host:players/state`, `host:progress/write`, `host:registry/read` and
    /// `host:worlds/read`.
    ///
    /// # Errors
    ///
    /// A stale handle or a missing permission.
    pub fn tick(
        &mut self,
        ctx: &mut Ctx,
        players: &[(PlayerHandle, [f64; 3])],
    ) -> Result<(), Error> {
        for &(player, at) in players {
            // Where a player that never moved stands.
            let body = self.players.entry(player).or_insert_with(|| Body {
                at: Some(at),
                on_ground: true,
                ..Body::default()
            });
            // Asked each tick: no event says that a player lay down or got up.
            let asleep = ctx.bed(player)?.is_some();
            if asleep != core::mem::replace(&mut body.asleep, asleep) {
                // Lying down and getting up move the player, who walks no way.
                body.at = None;
                if asleep {
                    ctx.set_statistic(player, StatKind::Custom, "minecraft:time_since_rest", 0)?;
                }
            }
            custom(ctx, player, "minecraft:play_time", 1)?;
            custom(ctx, player, "minecraft:total_world_time", 1)?;
            custom(ctx, player, "minecraft:time_since_death", 1)?;
            if !asleep {
                custom(ctx, player, "minecraft:time_since_rest", 1)?;
            }
            body.stance = ctx.stance(player)?;
            if body.stance.sneaking {
                custom(ctx, player, "minecraft:sneak_time", 1)?;
            }
        }
        self.count(ctx, None)
    }

    /// Counts the kept moves, of `who` or of every player.
    fn count(&mut self, ctx: &mut Ctx, who: Option<PlayerHandle>) -> Result<(), Error> {
        let bodies = &self.players;
        let stance = |player| bodies.get(&player).map(|b| b.stance).unwrap_or_default();
        self.moves.count(ctx, who, stance)
    }

    /// Keeps a move in the world `world`, whose distance and jump the next
    /// [`Counter::tick`] or [`Counter::write_moves`] counts. React to
    /// `orewyn:player/move`. It makes no host call, but for a player who is
    /// [`Counter::leaving`], whose move it counts at once.
    ///
    /// # Errors
    ///
    /// A stale handle or a missing permission.
    pub fn moved(&mut self, ctx: &mut Ctx, world: &str, event: &PlayerMove) -> Result<(), Error> {
        let player = event.player;
        let body = self.players.entry(player).or_default();
        let was_on_ground = core::mem::replace(&mut body.on_ground, event.on_ground);
        let leaving = body.leaving;
        let Some(to) = event.position.map(<[f64; 3]>::from) else {
            return Ok(());
        };
        if let Some(from) = body.at.replace(to) {
            let jumped = was_on_ground && !event.on_ground && to[1] > from[1];
            self.moves
                .keep(world, player, [from, to], event.on_ground, jumped);
        }
        if leaving {
            self.count(ctx, Some(player))
        } else {
            Ok(())
        }
    }

    /// Counts the moves that [`Counter::moved`] kept, and forgets them. For a
    /// plugin that does not call [`Counter::tick`]: call it once each tick.
    /// Needs `host:blocks/read`, `host:clients/read`, `host:progress/write`,
    /// `host:registry/read` and `host:worlds/read`.
    ///
    /// # Errors
    ///
    /// A stale handle or a missing permission.
    pub fn write_moves(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        for player in self.moves.players() {
            self.players.entry(player).or_default().stance = ctx.stance(player)?;
        }
        self.count(ctx, None)
    }

    /// The player is somewhere else without having moved there: a teleport, a
    /// respawn, a change of world or a wake.
    pub fn displaced(&mut self, player: PlayerHandle) {
        self.players.entry(player).or_default().at = None;
    }

    /// The player is about to leave: counts the moves that are still kept, with
    /// the stance last asked, and each later move at once. React to
    /// `orewyn:player/quit`: at `orewyn:world/player-left` the statistics of the
    /// player can no longer be written. Needs what [`Counter::write_moves`]
    /// needs.
    ///
    /// # Errors
    ///
    /// A missing permission.
    pub fn leaving(&mut self, ctx: &mut Ctx, player: PlayerHandle) -> Result<(), Error> {
        self.players.entry(player).or_default().leaving = true;
        self.count(ctx, Some(player))
    }

    /// The player left the instance.
    pub fn left(&mut self, player: PlayerHandle) {
        self.players.remove(&player);
    }

    /// Counts a death, what killed and a kill by a player. React to
    /// `orewyn:player/died`.
    ///
    /// # Errors
    ///
    /// A stale handle or a missing permission.
    pub fn died(&mut self, ctx: &mut Ctx, event: &PlayerDied) -> Result<(), Error> {
        let player = event.player;
        custom(ctx, player, "minecraft:deaths", 1)?;
        for key in ["minecraft:time_since_rest", "minecraft:time_since_death"] {
            ctx.set_statistic(player, StatKind::Custom, key, 0)?;
        }
        match &event.killer {
            Killer::None => Ok(()),
            Killer::Mob(mob) => ctx.add_statistic(player, StatKind::KilledBy, mob, 1),
            &Killer::Player(killer) => {
                ctx.add_statistic(player, StatKind::KilledBy, "minecraft:player", 1)?;
                ctx.add_statistic(killer, StatKind::Killed, "minecraft:player", 1)?;
                custom(ctx, killer, "minecraft:player_kills", 1)
            }
        }
    }
}
