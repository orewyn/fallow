//! Hearing the bell that a player rings, and ringing the bell that a projectile hits.

use orewyn::blocks::{Level, Strike, StrikeOutcome};
use orewyn::prelude::*;
use orewyn::world::host::worlds::read;

use super::Mobs;

impl Mobs {
    /// Whether the block at `at` is a bell, which then rings for the villagers.
    ///
    /// `ponytail:` only a player's use of it: not an arrow or redstone. Upgrade path: an event
    /// of a rung bell.
    pub(super) fn hear_bell(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        at: BlockPos,
    ) -> Result<bool, Error> {
        let Some(state) = ctx.block(world, at)? else {
            return Ok(false);
        };
        if !ctx.block_state_name(state)?.starts_with("minecraft:bell") {
            return Ok(false);
        }
        let id = read::id(world.to_wit()).map_err(Error::from)?;
        self.village.ring(&id, at);
        Ok(true)
    }
}

/// The highest hit on a bell's side that still rings it.
const TOP: f64 = 0.8124;
/// The block event that rings a bell.
const RING: u8 = 1;
/// The sides of a block in vanilla's order: down, up, north, south, west, east.
const NORTH: u8 = 2;
const WEST: u8 = 4;

/// Rings the bell at `at` if the projectile met a side that it swings to.
pub(super) fn struck(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    at: BlockPos,
    strike: &Strike,
) -> Result<StrikeOutcome, Error> {
    let Some(state) = level.get(at) else {
        return Ok(StrikeOutcome::Nothing);
    };
    let name = ctx.block_state_name(state)?;
    let height = strike.point.y - f64::from(at.y);
    if !name.starts_with("minecraft:bell[") || !swings(&name, strike.face) || height > TOP {
        return Ok(StrikeOutcome::Nothing);
    }
    level.event(at, RING, strike.face)?;
    let sound = Sound::new("block.bell.use")
        .category(SoundCategory::Block)
        .volume(2.0);
    let centre = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
    ctx.play_sound_at(level.world(), &sound, centre)?;
    Ok(StrikeOutcome::Rang)
}

/// Whether the bell of the state `name` swings when its side `face` is hit: along its facing on
/// a floor, across it on a wall, and every way under a ceiling.
fn swings(name: &str, face: u8) -> bool {
    if !(NORTH..=5).contains(&face) {
        return false;
    }
    let along_x = name.contains("facing=west") || name.contains("facing=east");
    let same_axis = along_x == (face >= WEST);
    if name.contains("attachment=floor") {
        same_axis
    } else {
        name.contains("attachment=ceiling") || !same_axis
    }
}
