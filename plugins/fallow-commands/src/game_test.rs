//! `/test`: runs, resets, stops and clears the game tests of data packs, with vanilla's
//! messages. One test runs at a time, and it is named in full.

use alloc::format;

use orewyn::nbt;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

use crate::common::full_id;

/// How far `runclosest` and `resetclosest` look, in blocks.
const NEAR: i32 = 15;
/// How far `clearall` looks without a radius.
pub const CLEAR_RADIUS: i32 = 250;
/// The chunks of one read of block entities, well within what one answer holds.
const CHUNKS_A_READ: usize = 256;
/// The most changes to tests that a plugin makes in one tick.
const CHANGES_A_TICK: usize = 64;
/// Why a test environment function cannot run, reset, clear or stop tests.
const IN_ENVIRONMENT: &str = "A test environment function cannot run or stop tests";

/// A test instance block.
struct Found {
    at: BlockPos,
    /// The test it names.
    test: Option<String>,
}

fn allowed(ctx: &mut Ctx) -> Result<(), Error> {
    if ctx.in_test_environment()? {
        return Err(Error::new(IN_ENVIRONMENT));
    }
    Ok(())
}

/// The test instance block of `entity`, if it is one.
fn found(at: BlockPos, entity: &[u8]) -> Option<Found> {
    let entity = nbt::read_unnamed(entity).ok()?;
    let Some(Tag::String(kind)) = entity.get("id") else {
        return None;
    };
    if full_id(kind) != "minecraft:test_instance_block" {
        return None;
    }
    let test = match entity.get("data") {
        Some(Tag::Compound(data)) => match data.get("test") {
            Some(Tag::String(test)) => Some(test.clone()),
            _ => None,
        },
        _ => None,
    };
    Some(Found { at, test })
}

fn distance(a: BlockPos, b: BlockPos) -> i64 {
    [(a.x, b.x), (a.y, b.y), (a.z, b.z)]
        .into_iter()
        .map(|(a, b)| i64::from(a.abs_diff(b)).pow(2))
        .sum()
}

/// The test instance blocks of the loaded chunks within `radius` of `from`, the closest first.
fn near(ctx: &Ctx, world: WorldHandle, from: BlockPos, radius: i32) -> Result<Vec<Found>, Error> {
    let span = |at: i32| (at.saturating_sub(radius) >> 4)..=(at.saturating_add(radius) >> 4);
    let chunks: Vec<[i32; 2]> = span(from.x)
        .flat_map(|x| span(from.z).map(move |z| [x, z]))
        .collect();
    let reach = i64::from(radius).pow(2);
    let mut all = Vec::new();
    for batch in chunks.chunks(CHUNKS_A_READ) {
        let entities = ctx.block_entities(world, batch)?;
        let within = entities.iter().filter(|e| distance(e.at, from) <= reach);
        all.extend(within.filter_map(|e| found(e.at, &e.nbt)));
    }
    all.sort_by_key(|f| (distance(f.at, from), f.at.x, f.at.y, f.at.z));
    Ok(all)
}

/// The closest test instance block, which must name a test that has a structure.
fn closest(ctx: &Ctx, world: WorldHandle, from: BlockPos, none: &str) -> Result<Found, Error> {
    let found = near(ctx, world, from, NEAR)?.into_iter().next();
    let found = found.ok_or_else(|| Error::from(String::from(none)))?;
    let BlockPos { x, y, z } = found.at;
    let unable = |why| {
        Error::from(format!(
            "Unable to run test instance at {x}, {y}, {z} since it has {why}"
        ))
    };
    let Some(test) = found.test.as_deref() else {
        return Err(unable("an undefined test"));
    };
    match ctx.check_test(world, found.at, test) {
        Err(why) if why.message().starts_with("Test structure") => Err(unable("no test structure")),
        Err(why) if why.message().ends_with("could not be found") => {
            Err(unable("an undefined test"))
        }
        // The test is not loaded as a whole: the run says so.
        _ => Ok(found),
    }
}

/// Sets a test instance block for `test` three blocks south of `from`, on the ground, and
/// runs it, as `/test run` does.
///
/// # Errors
///
/// When the test cannot start, with vanilla's words for why.
pub fn run_test(
    ctx: &mut Ctx,
    world: WorldHandle,
    from: BlockPos,
    test: &str,
) -> Result<Text, Error> {
    allowed(ctx)?;
    let column = BlockPos::new(from.x, 0, from.z);
    let top = ctx.height(world, HeightKind::WorldSurface, column)?;
    let top = top.ok_or_else(|| Error::new("That position is not loaded"))?;
    let at = BlockPos::new(from.x, top, from.z.saturating_add(3));
    let test = full_id(test);
    ctx.check_test(world, at, &test)?;
    ctx.run_test(world, at, &test, 0)?;
    Ok(text!("Running 1 test(s)..."))
}

/// Runs the closest test instance block, as `/test runclosest` does.
///
/// # Errors
///
/// When there is none close, or its test cannot start.
pub fn run_closest_test(ctx: &mut Ctx, world: WorldHandle, from: BlockPos) -> Result<Text, Error> {
    allowed(ctx)?;
    let found = closest(ctx, world, from, "No tests found")?;
    ctx.rerun_test(world, found.at, 0)?;
    Ok(text!("Running 1 test(s)..."))
}

/// Places the structure of the closest test anew, as `/test resetclosest` does.
///
/// # Errors
///
/// When there is no test instance block close, or it has no structure.
pub fn reset_closest_test(
    ctx: &mut Ctx,
    world: WorldHandle,
    from: BlockPos,
) -> Result<Text, Error> {
    allowed(ctx)?;
    let found = closest(ctx, world, from, "Could not find any tests to reset")?;
    ctx.stop_tests()?;
    ctx.reset_test(world, found.at)?;
    Ok(text!("Reset 1 structure(s)"))
}

/// Stops the tests of every world, as `/test stop` does.
///
/// # Errors
///
/// In a test environment function.
pub fn stop_all_tests(ctx: &mut Ctx) -> Result<(), Error> {
    allowed(ctx)?;
    ctx.stop_tests()
}

/// Takes away the test instance blocks within `radius` of `from`, the closest first and at
/// most 63 at a time, as `/test clearall` does.
///
/// # Errors
///
/// When there are none.
pub fn clear_tests(
    ctx: &mut Ctx,
    world: WorldHandle,
    from: BlockPos,
    radius: i32,
) -> Result<Text, Error> {
    allowed(ctx)?;
    ctx.stop_tests()?;
    let found = near(ctx, world, from, radius)?;
    if found.is_empty() {
        return Err(Error::new("Could not find any tests to clear"));
    }
    // The stop is one of the changes of this tick.
    let cleared = found.len().min(CHANGES_A_TICK - 1);
    for test in found.iter().take(cleared) {
        ctx.clear_test(world, test.at)?;
    }
    Ok(text!("Cleared {cleared} structure(s)"))
}
