//! Whether a point is under water, by the height of the water in its block, as vanilla
//! decides it for the eyes.

use orewyn::prelude::*;

/// The blocks that always hold a water source.
const ALWAYS_WET: [&str; 5] = [
    "minecraft:bubble_column",
    "minecraft:kelp",
    "minecraft:kelp_plant",
    "minecraft:seagrass",
    "minecraft:tall_seagrass",
];

/// The eighths of water in the block of a state, such as `minecraft:water[level=3]`: 8 for a
/// source and for falling water, and `None` without water.
fn amount(state: &str) -> Option<u8> {
    let (block, properties) = state.split_once('[').unwrap_or((state, ""));
    let mut properties = properties.trim_end_matches(']').split(',');
    if block == "minecraft:water" {
        let level: u8 = properties
            .find_map(|p| p.strip_prefix("level="))
            .and_then(|level| level.parse().ok())
            .unwrap_or(0);
        return Some(if level < 8 { 8 - level } else { 8 });
    }
    let wet = ALWAYS_WET.contains(&block) || properties.any(|p| p == "waterlogged=true");
    wet.then_some(8)
}

/// The eighths of water in the block at `at`. A chunk that is not loaded holds none.
fn at(ctx: &mut Ctx, world: WorldHandle, at: BlockPos) -> Result<Option<u8>, Error> {
    let Some(state) = ctx.block(world, at)? else {
        return Ok(None);
    };
    Ok(amount(&ctx.block_state_name(state)?))
}

/// Whether the water of the block that `point` is in reaches above it. A block of water
/// holds eight ninths, and the whole block below more water.
pub(crate) fn covers(ctx: &mut Ctx, world: WorldHandle, point: Vec3) -> Result<bool, Error> {
    #[expect(clippy::cast_possible_truncation, reason = "a position in the world")]
    let [x, y, z] = [point.x, point.y, point.z].map(|v| libm::floor(v) as i32);
    let Some(eighths) = at(ctx, world, BlockPos::new(x, y, z))? else {
        return Ok(false);
    };
    let above = at(ctx, world, BlockPos::new(x, y + 1, z))?;
    let height = if above.is_some() {
        1.0
    } else {
        f64::from(eighths) / 9.0
    };
    Ok(point.y - f64::from(y) < height)
}
