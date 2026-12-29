//! The counters that need to know what came before: moves and time.

use alloc::collections::BTreeMap;

use orewyn::prelude::*;

use crate::custom;
use crate::travel::{Move, Surface, travel};

/// How far the eyes of a standing player are above its feet.
const EYES: f64 = 1.62;
/// Vanilla takes no longer move of one packet, squared: a longer one is no move of
/// the player, such as the first one after it leaves a vehicle.
const LONGEST: f64 = 100.0;
/// The same for a glide.
const LONGEST_GLIDE: f64 = 300.0;

#[derive(Debug, Default)]
struct Body {
    /// Where the player last was; `None` until the next move says.
    at: Option<[f64; 3]>,
    on_ground: bool,
    asleep: bool,
}

/// What a plugin keeps to count the time and the moves of its players.
// ponytail: a reload forgets who sleeps, and counts their time since rest until
// they wake. Upgrade path: the save and restore hooks.
#[derive(Debug, Default)]
pub struct Counter {
    players: BTreeMap<PlayerHandle, Body>,
    surfaces: BTreeMap<BlockState, Surface>,
}

impl Counter {
    /// Counts one tick of each player that is online, with where it stands. Call
    /// it once each tick. Needs `host:clients/read` and `host:progress/write`.
    ///
    /// # Errors
    ///
    /// A stale handle or a missing permission.
    // ponytail: adds each counter each tick. Upgrade path: add up and write once
    // a second, when many players make the calls show in the tick time.
    pub fn tick(
        &mut self,
        ctx: &mut Ctx,
        players: &[(PlayerHandle, [f64; 3])],
    ) -> Result<(), Error> {
        for &(player, at) in players {
            // Where a player that never moved stands.
            let body = self.players.entry(player).or_insert(Body {
                at: Some(at),
                on_ground: true,
                asleep: false,
            });
            let asleep = body.asleep;
            custom(ctx, player, "minecraft:play_time", 1)?;
            custom(ctx, player, "minecraft:total_world_time", 1)?;
            custom(ctx, player, "minecraft:time_since_death", 1)?;
            if !asleep {
                custom(ctx, player, "minecraft:time_since_rest", 1)?;
            }
            if ctx.stance(player)?.sneaking {
                custom(ctx, player, "minecraft:sneak_time", 1)?;
            }
        }
        Ok(())
    }

    /// Counts a move in the world `world`: its distance, and a jump. React to
    /// `orewyn:player/move`. Needs `host:blocks/read`, `host:worlds/read`,
    /// `host:clients/read` and `host:progress/write`.
    ///
    /// # Errors
    ///
    /// A stale handle or a missing permission.
    pub fn moved(&mut self, ctx: &mut Ctx, world: &str, event: &PlayerMove) -> Result<(), Error> {
        let player = event.player;
        let body = self.players.entry(player).or_default();
        let was_on_ground = core::mem::replace(&mut body.on_ground, event.on_ground);
        let Some(to) = event.position.map(<[f64; 3]>::from) else {
            return Ok(());
        };
        let Some(from) = body.at.replace(to) else {
            return Ok(());
        };
        let stance = ctx.stance(player)?;
        let squared: f64 = (0..3).map(|i| (to[i] - from[i]) * (to[i] - from[i])).sum();
        let longest = if stance.gliding {
            LONGEST_GLIDE
        } else {
            LONGEST
        };
        if squared == 0.0 || squared > longest {
            return Ok(());
        }
        if was_on_ground && !event.on_ground && to[1] > from[1] {
            custom(ctx, player, "minecraft:jump", 1)?;
        }
        let [eyes, feet] = self.surfaces_at(ctx, world, to)?;
        let step = Move {
            from,
            to,
            on_ground: event.on_ground,
            stance,
            eyes,
            feet,
        };
        match travel(&step) {
            Some((key, distance)) => custom(ctx, player, key, distance),
            None => Ok(()),
        }
    }

    /// The surfaces at the eyes and at the feet of a player at `at`.
    fn surfaces_at(
        &mut self,
        ctx: &mut Ctx,
        world: &str,
        at: [f64; 3],
    ) -> Result<[Surface; 2], Error> {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a block coordinate; saturates"
        )]
        let block = |y: f64| [at[0], y, at[2]].map(|v| libm::floor(v) as i32);
        let world = ctx.world(world)?;
        let states = ctx.blocks(world, &[block(at[1] + EYES), block(at[1])])?;
        let mut surfaces = [Surface::Other; 2];
        for (surface, state) in surfaces.iter_mut().zip(states) {
            let Some(state) = state else { continue };
            *surface = if let Some(&known) = self.surfaces.get(&state) {
                known
            } else {
                let name = ctx.block_state_name(state)?;
                let climbable = ctx.block_tagged(&name, "minecraft:climbable")?;
                let known = Surface::of(&name, climbable);
                self.surfaces.insert(state, known);
                known
            };
        }
        Ok(surfaces)
    }

    /// The player is somewhere else without having moved there: a teleport, a
    /// respawn, a change of world or a wake.
    pub fn displaced(&mut self, player: PlayerHandle) {
        self.players.entry(player).or_default().at = None;
    }

    /// The player left the instance.
    pub fn left(&mut self, player: PlayerHandle) {
        self.players.remove(&player);
    }

    /// Counts a sleep in the bed of `event`, in the world `world`, and starts the
    /// time since rest again. React to `orewyn:player/sleep`.
    ///
    /// # Errors
    ///
    /// A stale handle or a missing permission.
    pub fn slept(&mut self, ctx: &mut Ctx, world: &str, event: &PlayerSleep) -> Result<(), Error> {
        let player = event.player;
        let body = self.players.entry(player).or_default();
        body.asleep = true;
        body.at = None;
        let world = ctx.world(world)?;
        let bed = match ctx.block(world, event.bed)? {
            Some(state) => ctx.block_state_name(state)?,
            None => return Ok(()),
        };
        ctx.set_statistic(player, StatKind::Custom, "minecraft:time_since_rest", 0)?;
        let key = if bed.starts_with("minecraft:straw_bed") {
            "minecraft:sleep_in_straw_bed"
        } else {
            "minecraft:sleep_in_bed"
        };
        custom(ctx, player, key, 1)
    }

    /// The player got up. React to `orewyn:player/wake`.
    pub fn woke(&mut self, player: PlayerHandle) {
        let body = self.players.entry(player).or_default();
        body.asleep = false;
        body.at = None;
    }

    /// Counts a death, and a kill by a player. React to `orewyn:player/death`.
    ///
    /// # Errors
    ///
    /// A stale handle or a missing permission.
    pub fn died(&mut self, ctx: &mut Ctx, event: &PlayerDeath) -> Result<(), Error> {
        let player = event.player;
        custom(ctx, player, "minecraft:deaths", 1)?;
        for key in ["minecraft:time_since_rest", "minecraft:time_since_death"] {
            ctx.set_statistic(player, StatKind::Custom, key, 0)?;
        }
        let Some(killer) = event.killer else {
            return Ok(());
        };
        ctx.add_statistic(player, StatKind::KilledBy, "minecraft:player", 1)?;
        ctx.add_statistic(killer, StatKind::Killed, "minecraft:player", 1)?;
        custom(ctx, killer, "minecraft:player_kills", 1)
    }
}
