//! Monster spawners, as in vanilla: while a living player is near, a spawner counts its delay
//! down, spawns mobs around itself and draws the next delay and mob.
//!
//! Orewyn keeps the block entity, applies the spawn rules of each type and owns the mobs
//! ([`Level::spawn_natural`]). A spawn egg used on a spawner is Orewyn's too.
//!
//! `ponytail:` the count of a spawner that is gone stays in memory. Another spawner at its
//! place takes it over only if it has the same saved delay. Upgrade path: drop the count when
//! the block is removed.

mod settings;

use alloc::collections::BTreeMap;

use orewyn::blocks::Level;
use orewyn::nbt::{self, Compound, Tag};
use orewyn::prelude::*;

use settings::Settings;

/// The level event of the smoke and flames of a spawn.
const SPAWNED: i32 = 2004;
/// The most mobs that one spawn tries, whatever `SpawnCount` says.
const MOST: i64 = 64;

/// The spawners that a plugin runs. Call [`Spawners::tick`] from the `block-entity-tick` of
/// `minecraft:spawner`. Needs `host:blocks/behaviour`, `host:entities/read`,
/// `host:entities/write`, `host:worlds/read`, `host:players/read`, `host:players/state` and
/// `host:clients/read`.
#[derive(Default)]
pub struct Spawners {
    held: BTreeMap<(WorldHandle, BlockPos), Held>,
}

/// What is kept of one spawner.
#[derive(Default)]
struct Held {
    /// The saved delay when the count began, and the ticks that are left.
    counted: Option<(i64, i64)>,
    /// The block entity and what it says, which is read again only when it changed.
    read: Option<(Vec<u8>, Settings)>,
}

impl Spawners {
    /// One game tick of the spawner at `at`.
    ///
    /// # Errors
    ///
    /// When a permission is missing, or the host refuses a change.
    pub fn tick(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
    ) -> Result<(), Error> {
        let world = level.world();
        if ctx.game_rule(world, "spawner_blocks_work")? != "true" {
            return Ok(());
        }
        let Some(nbt) = level.block_entity(at)? else {
            return Ok(());
        };
        let mut held = self.held.remove(&(world, at)).unwrap_or_default();
        let result = run(ctx, level, at, &mut held, nbt);
        self.held.insert((world, at), held);
        result
    }
}

/// The count of a spawner with a block entity, one tick on.
fn run(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    at: BlockPos,
    held: &mut Held,
    nbt: Vec<u8>,
) -> Result<(), Error> {
    let read = held.read.take().filter(|r| r.0 == nbt);
    let (bytes, settings) = read.unwrap_or_else(|| {
        let settings = Settings::read(&nbt);
        (nbt, settings)
    });
    let done = if player_near(ctx, level.world(), at, settings.player_range)? {
        // A delay that something else wrote starts the count again.
        let counted = held.counted.filter(|c| c.0 == settings.delay);
        let mut random = level.random(at);
        match counted.map_or(settings.delay, |c| c.1) {
            -1 => redraw(level, at, &bytes, &settings, &mut random).map(Some),
            left if left <= 0 => spawn(level, at, &bytes, &settings, &mut random),
            left => Ok(Some((settings.delay, left - 1))),
        }
    } else {
        Ok(None)
    };
    held.read = Some((bytes, settings));
    if let Some(counted) = done? {
        held.counted = Some(counted);
    }
    Ok(())
}

/// Whether a living player who is no spectator is within `range` of the middle of the block
/// at `at`.
fn player_near(ctx: &mut Ctx, world: WorldHandle, at: BlockPos, range: i64) -> Result<bool, Error> {
    let [x, y, z] = [at.x, at.y, at.z].map(|c| f64::from(c) + 0.5);
    #[expect(clippy::cast_precision_loss, reason = "a range is a short")]
    let range = range as f64;
    // A hook does not know the tick, so the players are asked for each spawner.
    for player in ctx.players()? {
        let gap = [
            player.position.x - x,
            player.position.y - y,
            player.position.z - z,
        ];
        if player.world == world
            && gap.iter().map(|d| d * d).sum::<f64>() < range * range
            && ctx.game_mode(player.handle)? != GameMode::Spectator
            && ctx.vitals(player.handle)?.health > 0.0
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Draws the next delay and mob, saves both and tells the clients. Returns the new count.
fn redraw(
    level: &mut Level<'_>,
    at: BlockPos,
    bytes: &[u8],
    settings: &Settings,
    random: &mut Random,
) -> Result<(i64, i64), Error> {
    let span = settings.max_delay.saturating_sub(settings.min_delay);
    let extra = random.below(u64::try_from(span).unwrap_or(0));
    let extra = i64::try_from(extra).unwrap_or(0);
    // The delay is a short in the block entity.
    let delay = settings.min_delay.saturating_add(extra);
    let delay = delay.clamp(0, i64::from(i16::MAX));
    let mut saved: Compound = nbt::read_unnamed(bytes).unwrap_or_default();
    let short = i16::try_from(delay).unwrap_or(i16::MAX);
    saved.insert("Delay".into(), Tag::Short(short));
    if let Some(next) = settings.drawn(random) {
        saved.insert("SpawnData".into(), Tag::Compound(next.data()));
    }
    level.set_block_entity(at, &nbt::write_unnamed(&saved))?;
    // The client starts its own count again.
    if let Some(state) = level.get(at) {
        level.show_event(at, state, 1, 0)?;
    }
    Ok((delay, delay))
}

/// Tries the mobs of one spawn, and draws the next one if any appeared or none can. Returns
/// the new count, or `None` to try again in the next tick.
fn spawn(
    level: &mut Level<'_>,
    at: BlockPos,
    bytes: &[u8],
    settings: &Settings,
    random: &mut Random,
) -> Result<Option<(i64, i64)>, Error> {
    let drawn = match &settings.next {
        Some(next) => Some(next),
        None => settings.drawn(random),
    };
    let Some((next, kind)) = drawn.and_then(|n| Some((n, n.kind()?))) else {
        return redraw(level, at, bytes, settings, random).map(Some);
    };
    let range = f64::from(i32::try_from(settings.range).unwrap_or(0));
    let block = [at.x, at.y, at.z].map(f64::from);
    let low = block.map(|c| c - range);
    let high = block.map(|c| c + 1.0 + range);
    let mut spawned = false;
    for _ in 0..settings.count.min(MOST) {
        let feet = around(block, range, random);
        #[expect(clippy::cast_possible_truncation, reason = "an angle below 360")]
        let yaw = (random.unit() * 360.0) as f32;
        // ponytail: Orewyn answers whether a mob may appear only by spawning it, so the
        // limit is checked first. At the limit the next delay is drawn also where vanilla
        // would try another place in the next tick. Upgrade path: a question without the
        // spawn.
        if i64::from(level.count_entities(kind, low, high)?) >= settings.max_nearby {
            return redraw(level, at, bytes, settings, random).map(Some);
        }
        // A type that is no mob waits for the next delay, as in vanilla.
        let Ok(may) = level.spawn_natural(kind, feet, yaw, next.entity(), next.light) else {
            return redraw(level, at, bytes, settings, random).map(Some);
        };
        if may {
            level.effect(at, SPAWNED, 0)?;
            spawned = true;
        }
    }
    if spawned {
        return redraw(level, at, bytes, settings, random).map(Some);
    }
    Ok(None)
}

/// A place for a mob around the spawner at `block`: across by a triangle of `range`, and one
/// block below to one above.
fn around([x, y, z]: [f64; 3], range: f64, random: &mut Random) -> [f64; 3] {
    let mut across = |centre: f64| centre + (random.unit() - random.unit()) * range + 0.5;
    let (x, z) = (across(x), across(z));
    let up = f64::from(u32::try_from(random.below(3)).unwrap_or(1));
    [x, y + up - 1.0, z]
}
