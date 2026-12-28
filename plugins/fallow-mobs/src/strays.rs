//! The stray cats of villages, as vanilla's `CatSpawner` makes them: once a minute a place
//! near one player is tried, and a cat appears there when it has beds and few cats around.
//! Huts need no spawner here, as the list of the swamp hut brings their cat.
//!
//! `ponytail:` a bed counts whether a villager has claimed it or not, so five beds that
//! players put down bring cats too. Upgrade path: count claimed homes once villagers claim them
//! (fallow#249). A cat appears at the height of the player, as in vanilla.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;

use fallow_nearby::feet;
use orewyn::cmd::Ran;
use orewyn::events::CommandSource;
use orewyn::prelude::*;

/// The ticks between two tries.
pub const EVERY: u64 = 1_200;
/// The nearest and farthest that a try is from the player, on x and on z.
const NEAR: u64 = 8;
const SPREAD: u64 = 24;
/// How far the beds and the other cats of a place are.
const REACH: i32 = 48;
/// The cats within reach above and below.
const HEIGHT: i32 = 8;
/// More beds than this make a village.
const BEDS: usize = 4;
/// No cat appears where this many are.
const CATS: i32 = 5;
/// The tags of the two lines: the count of the cats, and the summon that follows it.
const COUNT: u32 = 1;
const DONE: u32 = 0;

/// The tries of a plugin that spawns stray cats. A plugin calls [`Strays::try_one`] every
/// [`EVERY`] ticks, and passes its answers to [`Strays::beds`] and [`Strays::counted`].
#[derive(Debug, Default)]
pub struct Strays {
    /// The worlds whose mobs the plugin runs, by the slot and generation of their handles.
    run: BTreeSet<(u32, u32)>,
    /// The ID of each world with a loaded chunk, which a command line needs.
    ids: BTreeMap<WorldHandle, String>,
    /// The place of the try that waits for its beds.
    searching: Option<(Ticket, String, BlockPos)>,
    /// The place of the try that waits for its count of cats.
    counting: Option<(String, BlockPos)>,
}

impl Strays {
    /// Takes note that the plugin runs the mobs of the world of a handle of the contract.
    pub fn runs(&mut self, slot: u32, generation: u32) {
        self.run.insert((slot, generation));
    }

    /// Takes note of the ID of a world.
    pub fn named(&mut self, world: WorldHandle, id: &str) {
        self.ids.entry(world).or_insert_with(|| id.into());
    }

    /// Tries a place near one player.
    ///
    /// # Errors
    ///
    /// When the host refuses a read or the search.
    pub fn try_one(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        let mut here = Vec::new();
        for player in ctx.online_players()? {
            let world = ctx.world_of(player)?;
            let handle = world.to_wit();
            if !self.run.contains(&(handle.slot, handle.generation)) {
                continue;
            }
            if let (Some(id), Some(at)) = (self.ids.get(&world), feet(ctx, player)) {
                here.push((world, id.clone(), at));
            }
        }
        let mut random = ctx.random(0);
        let count = u64::try_from(here.len()).unwrap_or(0);
        let Some((world, id, feet)) = usize::try_from(random.below(count))
            .ok()
            .and_then(|one| here.into_iter().nth(one))
        else {
            return Ok(());
        };
        if ctx.game_rule(world, "spawn_mobs")? != "true" {
            return Ok(());
        }
        let mut off = |of: f64| {
            let far = f64::from(u32::try_from(NEAR + random.below(SPREAD)).unwrap_or(0));
            let side = if random.below(2) == 0 { far } else { -far };
            #[allow(
                clippy::cast_possible_truncation,
                reason = "a position of a world fits"
            )]
            let at = libm::floor(of + side) as i32;
            at
        };
        let (x, z) = (off(feet.x), off(feet.z));
        #[allow(
            clippy::cast_possible_truncation,
            reason = "a position of a world fits"
        )]
        let at = BlockPos {
            x,
            y: libm::floor(feet.y) as i32,
            z,
        };
        if stands(ctx, world, at)? {
            let ticket = ctx.find_points(world, at, REACH.unsigned_abs(), "minecraft:home")?;
            self.searching = Some((ticket, id, at));
        }
        Ok(())
    }

    /// Takes the beds that a search found, and counts the cats where they make a village.
    ///
    /// # Errors
    ///
    /// When the host refuses the line.
    pub fn beds(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<BlockPos>>) -> Result<(), Error> {
        let Some((_, id, at)) = self.searching.take_if(|s| s.0 == reply.ticket) else {
            return Ok(());
        };
        let near = |bed: &&BlockPos| {
            let [x, y, z] = [bed.x - at.x, bed.y - at.y, bed.z - at.z].map(i64::from);
            x * x + y * y + z * z <= i64::from(REACH * REACH)
        };
        let beds = reply.result.as_ref().map_err(Clone::clone)?;
        if beds.iter().filter(near).count() <= BEDS {
            return Ok(());
        }
        let BlockPos { x, y, z } = at;
        let (low_x, low_y, low_z) = (x - REACH, y - HEIGHT, z - REACH);
        let (wide, high) = (REACH * 2, HEIGHT * 2);
        let line = format!(
            "execute if entity @e[type=minecraft:cat,x={low_x},y={low_y},z={low_z},\
             dx={wide},dy={high},dz={wide}]"
        );
        ctx.run_command(&CommandSource::server(&id), &line, COUNT)?;
        self.counting = Some((id, at));
        Ok(())
    }

    /// Takes the count of the cats, and summons one where few are.
    ///
    /// # Errors
    ///
    /// When the host refuses the line.
    pub fn counted(&mut self, ctx: &mut Ctx, ran: &Ran) -> Result<(), Error> {
        if ran.tag != COUNT {
            return Ok(());
        }
        let Some((id, BlockPos { x, y, z })) = self.counting.take() else {
            return Ok(());
        };
        if ran.result < CATS {
            let line = format!("summon minecraft:cat {x}.5 {y} {z}.5");
            ctx.run_command(&CommandSource::server(&id), &line, DONE)?;
        }
        Ok(())
    }
}

/// Whether a cat can stand at `at`: on a full block, with nothing in its way.
fn stands(ctx: &mut Ctx, world: WorldHandle, at: BlockPos) -> Result<bool, Error> {
    let BlockPos { x, y, z } = at;
    let Some(below) = ctx.block(world, BlockPos { x, y: y - 1, z })? else {
        return Ok(false);
    };
    let Some(there) = ctx.block(world, at)? else {
        return Ok(false);
    };
    let there = ctx.block_properties(there)?;
    Ok(ctx.block_properties(below)?.full_cube && !there.solid && !there.liquid)
}
