//! Eyes of ender that are thrown: the search for the stronghold, the flight and its end.

use orewyn::prelude::*;

use crate::eye::EYE;
use crate::flight::{Flight, survives};
use crate::look::looks_at_frame;
use crate::nearby::{feet, hear, near};
use crate::rules::Portals;

/// The timer that moves the eyes, every tick while one flies.
const TIMER: &str = "eyes";
/// Vanilla's reach of a look at a block, and that of a creative player.
const REACH: [f64; 2] = [4.5, 5.0];
/// The height of a player's eyes, and of the point that a thrown eye starts at.
// ponytail: those of a standing player. Upgrade path: the pose in the position row.
const EYES: f64 = 1.62;
const HAND: f64 = 0.9;

/// The eyes that players threw and that are not done.
#[derive(Default)]
pub(crate) struct Throws {
    searches: Vec<Search>,
    // ponytail: a reload forgets the eyes in the air. Upgrade path: the save hook.
    flying: Vec<Flying>,
    thrown: u32,
}

struct Search {
    ticket: Ticket,
    player: PlayerHandle,
    world: WorldHandle,
    from: Vec3,
}

struct Flying {
    world: WorldHandle,
    number: u32,
    item: Item,
    flight: Flight,
    random: Random,
}

impl Portals {
    /// A use of an item. With an eye of ender it searches the nearest stronghold, and
    /// [`Portals::located`] throws the eye. Pass on `orewyn:player/use-item`. Needs the
    /// query `host:player/position` as `players`.
    pub fn use_item(&mut self, ctx: &mut Ctx, event: &PlayerUseItem) {
        let player = event.player;
        if event.item.as_deref() != Some(EYE)
            || self.throws.searches.iter().any(|s| s.player == player)
        {
            return;
        }
        let (Some(feet), Ok(world)) = (feet(ctx, player), ctx.world_of(player)) else {
            return;
        };
        let eyes = feet + Vec3::new(0.0, EYES, 0.0);
        let creative = ctx.game_mode(player).ok() == Some(GameMode::Creative);
        if looks_at_frame(
            ctx,
            world,
            eyes,
            event.rotation,
            REACH[usize::from(creative)],
        ) {
            return;
        }
        let block = block_of(feet);
        match ctx.locate_structure(world, "minecraft:stronghold", block, 100) {
            Ok(ticket) => self.throws.searches.push(Search {
                ticket,
                player,
                world,
                from: feet + Vec3::new(0.0, HAND, 0.0),
            }),
            Err(e) => ctx.warn(format!("could not search a stronghold: {e}")),
        }
    }

    /// The answer of a search: the eye leaves the hand towards the stronghold. With none in
    /// reach, and for an answer that is not one of these, nothing happens.
    pub fn located(&mut self, ctx: &mut Ctx, reply: &Answer<Option<BlockPos>>) {
        let searches = &mut self.throws.searches;
        let Some(index) = searches.iter().position(|s| s.ticket == reply.ticket) else {
            return;
        };
        let search = searches.swap_remove(index);
        let target = match &reply.result {
            Ok(Some(target)) => *target,
            Ok(None) => return,
            Err(e) => {
                ctx.warn(format!("could not search a stronghold: {e}"));
                return;
            }
        };
        if let Err(e) = self.launch(ctx, &search, target) {
            ctx.warn(format!("could not throw an eye: {e}"));
        }
    }

    /// Moves the eyes in the air, and ends the flight of those that are done. Pass on the
    /// timers.
    pub fn fly(&mut self, ctx: &mut Ctx, name: &str) {
        if name != TIMER {
            return;
        }
        // The host keeps the timer and the entities over a reload, which forgets the eyes.
        if self.throws.flying.is_empty()
            && let Err(e) = remove_eyes(ctx)
        {
            ctx.warn(format!("could not remove the eyes of before a reload: {e}"));
        }
        self.throws.flying.retain_mut(|eye| {
            eye.step(ctx).unwrap_or_else(|e| {
                ctx.warn(format!("lost an eye: {e}"));
                false
            })
        });
        if self.throws.flying.is_empty()
            && let Err(e) = ctx.cancel(TIMER)
        {
            ctx.warn(format!("could not stop the eyes: {e}"));
        }
    }

    fn launch(&mut self, ctx: &mut Ctx, search: &Search, target: BlockPos) -> Result<(), Error> {
        let Search {
            player,
            world,
            from,
            ..
        } = *search;
        // The player may have left the world, or the eye the inventory, during the search.
        if ctx.world_of(player)? != world {
            return Ok(());
        }
        let survival = ctx.game_mode(player)? != GameMode::Creative;
        // Vanilla drops the thrown stack at the end, with its name and all.
        let held = ctx
            .inventory(player)?
            .into_iter()
            .find(|(_, i)| i.id() == EYE);
        let item = match held {
            Some((_, item)) => item.count(1),
            None if survival => return Ok(()),
            None => Item::new(EYE),
        };
        self.throws.thrown = self.throws.thrown.wrapping_add(1);
        let number = self.throws.thrown;
        // A reload starts the numbers again, and an eye of before it may hold this one.
        ctx.remove_entity(world, number)?;
        ctx.spawn_entity(world, number, "eye_of_ender", from, [0.0, 0.0])?;
        // After the spawn: an eye that cannot fly stays in the hand.
        if survival {
            ctx.take_items(player, EYE, 1)?;
        }
        ctx.every(TIMER, 1)?;
        let mut random = ctx.random(u64::from(number));
        let pitch = launch_pitch(&mut random);
        let toward = Vec3::new(
            f64::from(target.x),
            f64::from(target.y),
            f64::from(target.z),
        );
        self.throws.flying.push(Flying {
            world,
            number,
            item,
            flight: Flight::new(from, toward),
            random,
        });
        let launch = Sound::new("minecraft:entity.ender_eye.launch").pitch(pitch);
        hear(ctx, world, from, &launch)?;
        ctx.raise_used_ender_eye(player, target)?;
        ctx.add_statistic(player, StatKind::Used, EYE, 1)
    }
}

impl Flying {
    /// One tick. Returns whether the eye flies on.
    fn step(&mut self, ctx: &mut Ctx) -> Result<bool, Error> {
        if self.flight.tick() {
            ctx.teleport_entity(self.world, self.number, self.flight.at, [0.0, 0.0])?;
            return Ok(true);
        }
        let (world, at) = (self.world, self.flight.at);
        ctx.remove_entity(world, self.number)?;
        hear(
            ctx,
            world,
            at,
            &Sound::new("minecraft:entity.ender_eye.death"),
        )?;
        if survives(&mut self.random) {
            let way = Vec3::new(
                self.random.unit() * 0.2 - 0.1,
                0.2,
                self.random.unit() * 0.2 - 0.1,
            );
            ctx.spawn_item(world, at, way, &self.item, 0)?;
        } else {
            // ponytail: particles in place of vanilla's level event 2003, which a timer cannot
            // play (orewyn/orewyn#2261).
            for player in near(ctx, world, at, 32.0) {
                ctx.particle(player, "portal", at, [0.5, 0.5, 0.5], 40)?;
            }
        }
        Ok(false)
    }
}

// ponytail: only in the worlds that have players. Upgrade path: save the eyes, which needs
// the stateful world, that this plugin's blocks rule out.
fn remove_eyes(ctx: &mut Ctx) -> Result<(), Error> {
    let players: Vec<_> = ctx
        .query("players")
        .map(|q| q.players().collect())
        .unwrap_or_default();
    for player in players {
        let world = ctx.world_of(player)?;
        for eye in ctx.entities(world)? {
            if eye.kind == "eye_of_ender" {
                ctx.remove_entity(world, eye.number)?;
            }
        }
    }
    Ok(())
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a player is inside the world border"
)]
fn block_of(at: Vec3) -> [i32; 3] {
    [at.x, at.y, at.z].map(|v| libm::floor(v) as i32)
}

/// Vanilla's pitch of the launch, from 0.33 to 0.5.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a number from 0 to 1 fits a float"
)]
fn launch_pitch(random: &mut Random) -> f32 {
    0.33 + 0.17 * random.unit() as f32
}
