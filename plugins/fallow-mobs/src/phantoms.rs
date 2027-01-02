//! The phantom spawner of vanilla: every minute or two, phantoms appear over the players who
//! have not slept for three days.
//!
//! `ponytail:` a dimension of a data pack without sky light counts as one with it, as the
//! contract does not tell. Upgrade path: read its type with `host:vanilla-data/read`.

use alloc::collections::BTreeMap;
use alloc::format;

use orewyn::blocks::Level;
use orewyn::mobs::block_of;
use orewyn::prelude::*;

mod sky;

/// The ticks between two calls of [`Phantoms::tick`].
pub const PHANTOM_EVERY: u32 = 20;
/// The ticks without sleep before phantoms may come: three days.
pub const RESTLESS: u32 = 72_000;
/// The least and the spread of the ticks between two visits of a world.
const WAIT: u64 = 1_200;
const SEA_LEVEL: f64 = 63.0;

/// Phantoms that wait for the blocks of their world.
#[derive(Debug)]
struct Flock {
    world: WorldHandle,
    over: BlockPos,
    feet: Vec3,
    count: u32,
}

/// The phantoms of the worlds whose mobs the plugin runs. A plugin calls [`Phantoms::tick`]
/// every [`PHANTOM_EVERY`] ticks and passes its visits to [`Phantoms::visited`]. It needs a
/// claim of a block hook, without which Orewyn makes no visit.
#[derive(Debug)]
pub struct Phantoms {
    /// The worlds whose mobs the plugin runs, by the slot and generation of their handles,
    /// and the game time of their next visit.
    run: BTreeMap<(u32, u32), Option<u64>>,
    flocks: Vec<Flock>,
    /// The ticks without sleep before phantoms may come.
    after: u32,
}

impl Default for Phantoms {
    fn default() -> Self {
        Self {
            run: BTreeMap::new(),
            flocks: Vec::new(),
            after: RESTLESS,
        }
    }
}

impl Phantoms {
    /// Takes note that the plugin runs the mobs of the world of a handle of the contract.
    pub fn runs(&mut self, slot: u32, generation: u32) {
        self.run.entry((slot, generation)).or_default();
    }

    /// Reads the setting `phantoms_after`, which takes the place of [`RESTLESS`], for a
    /// plugin that calls [`Phantoms::tick`] from a system of its own.
    pub fn configure(&mut self, ctx: &Ctx) {
        self.after = ctx.setting_as("phantoms_after").unwrap_or(RESTLESS);
    }

    /// Reads the setting `phantoms_after`, which takes the place of [`RESTLESS`], and starts
    /// the timer `phantoms`, on which [`Phantoms::tick`] is due.
    ///
    /// # Errors
    ///
    /// When the host refuses the timer.
    pub fn start(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        self.configure(ctx);
        ctx.every("phantoms", PHANTOM_EVERY)
    }

    /// Visits the worlds whose time has come, and asks for the blocks under which phantoms
    /// are to appear.
    ///
    /// # Errors
    ///
    /// When the host refuses a call.
    pub fn tick(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        // A visit that was not answered, as for a world that unloaded, is over.
        self.flocks.clear();
        if self.run.is_empty() {
            return Ok(());
        }
        let players = ctx.players()?;
        let mut random = ctx.random(0);
        let mut visited = Vec::new();
        for player in players {
            let world = player.world;
            if !visited.iter().any(|&(w, _)| w == world) {
                let due = self.due(ctx, world, WAIT + random.below(WAIT))?;
                visited.push((world, due && may_come(ctx, world)?));
            }
            if !visited.contains(&(world, true)) {
                continue;
            }
            if let Some(flock) = self.haunt(ctx, &player, &mut random)? {
                ctx.visit(world, flock.over)?;
                self.flocks.push(flock);
            }
        }
        Ok(())
    }

    /// Lets the phantoms appear that wait for the visit of `at`.
    pub fn visited(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        let world = level.world();
        let mine = |f: &Flock| f.world == world && f.over == at;
        let Some(found) = self.flocks.iter().position(mine) else {
            return;
        };
        let flock = self.flocks.swap_remove(found);
        // No rule of light holds them, as in vanilla.
        let any_light = Some([(0, 15), (0, 15)]);
        for one in 0..flock.count {
            // Side by side: Orewyn lets no spawned mob appear inside another.
            let feet = Vec3 {
                x: flock.feet.x + f64::from(one),
                ..flock.feet
            };
            if let Err(e) = level.spawn_natural("phantom", feet, 0.0, None, any_light) {
                ctx.warn(format!("could not spawn a phantom: {e}"));
            }
        }
    }

    /// Whether the visit of `world` is now. As in vanilla, the first comes at once.
    fn due(&mut self, ctx: &mut Ctx, world: WorldHandle, wait: u64) -> Result<bool, Error> {
        let handle = world.to_wit();
        let Some(next) = self.run.get_mut(&(handle.slot, handle.generation)) else {
            return Ok(false);
        };
        let now = ctx.game_time(world)?;
        if next.is_some_and(|at| now < at) {
            return Ok(false);
        }
        *next = Some(now + wait);
        Ok(true)
    }

    fn haunt(
        &self,
        ctx: &mut Ctx,
        player: &OnlinePlayer,
        random: &mut Random,
    ) -> Result<Option<Flock>, Error> {
        let (world, at) = (player.world, player.position);
        if at.y < SEA_LEVEL
            || ctx.game_mode(player.handle)? == GameMode::Spectator
            || ctx.vitals(player.handle)?.health <= 0.0
        {
            return Ok(None);
        }
        let block = block_of(at);
        let open = ctx
            .height(world, HeightKind::MotionBlocking, block)?
            .is_some_and(|top| top <= block.y);
        if !open {
            return Ok(None);
        }
        // Vanilla's number of the difficulty; peaceful has no visit.
        let hardness: u64 = match ctx.difficulty(world)? {
            Difficulty::Peaceful => 0,
            Difficulty::Easy => 1,
            Difficulty::Normal => 2,
            _ => 3,
        };
        let local = ctx.local_difficulty(world, block)?;
        let rested = ctx.statistic(player.handle, StatKind::Custom, "minecraft:time_since_rest")?;
        if !comes(rested, self.after, local, random) {
            return Ok(None);
        }
        let mut offset = |bound: u32, from: f64| {
            let drawn = u32::try_from(random.below(u64::from(bound))).unwrap_or(0);
            f64::from(drawn) + from
        };
        let feet = Vec3 {
            x: at.x + offset(21, -10.0),
            y: at.y + offset(15, 20.0),
            z: at.z + offset(21, -10.0),
        };
        let count = u32::try_from(1 + random.below(hardness + 1)).unwrap_or(1);
        Ok(Some(Flock {
            world,
            over: block_of(feet),
            feet,
            count,
        }))
    }
}

/// Whether the sky and the rules of `world` let phantoms come.
fn may_come(ctx: &mut Ctx, world: WorldHandle) -> Result<bool, Error> {
    for rule in ["spawn_mobs", "spawn_monsters", "spawn_phantoms"] {
        if ctx.game_rule(world, rule)? != "true" {
            return Ok(false);
        }
    }
    // Vanilla visits the Overworld alone.
    let dimension = ctx.dimension(world)?;
    if dimension == "minecraft:the_nether" || dimension == "minecraft:the_end" {
        return Ok(false);
    }
    let weather = ctx.weather(world)?;
    Ok(
        ctx.difficulty(world)? != Difficulty::Peaceful
            && sky::dark(ctx.world_time(world)?, weather),
    )
}

/// Vanilla asks for a difficulty harder than a draw of 0 to 3, then for a draw below the
/// ticks without rest to reach `after`.
fn comes(rested: i32, after: u32, local: f32, random: &mut Random) -> bool {
    #[expect(clippy::cast_precision_loss, reason = "a draw below 3000 is exact")]
    let hard = (random.below(3000) as f32) < local * 1000.0;
    hard && random.below(u64::try_from(rested.max(1)).unwrap_or(1)) >= u64::from(after)
}
