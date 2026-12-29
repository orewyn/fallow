//! What a travel builds: the partner portal and the platform of the End.

use orewyn::prelude::*;

use super::site::{Build, Part};

pub(super) fn portal(
    ctx: &mut Ctx,
    world: WorldHandle,
    build: &Build,
    axis_x: bool,
) -> Result<(), Error> {
    let obsidian = ctx.block_state("minecraft:obsidian")?;
    let air = ctx.block_state("minecraft:air")?;
    let axis = if axis_x { "x" } else { "z" };
    let portal = ctx.block_state(&format!("minecraft:nether_portal[axis={axis}]"))?;
    let frame: Vec<(BlockPos, BlockState)> = build
        .frame
        .iter()
        .map(|&(at, part)| {
            let state = if part == Part::Obsidian {
                obsidian
            } else {
                air
            };
            (at.into(), state)
        })
        .collect();
    ctx.set_blocks(world, &frame, true)?;
    let inside: Vec<(BlockPos, BlockState)> =
        build.portal.iter().map(|&at| (at.into(), portal)).collect();
    ctx.set_blocks(world, &inside, false)
}

/// The obsidian platform under `spawn` and the air above it.
pub(super) fn platform(
    ctx: &mut Ctx,
    world: WorldHandle,
    [x, y, z]: [i32; 3],
) -> Result<(), Error> {
    let obsidian = ctx.block_state("minecraft:obsidian")?;
    let air = ctx.block_state("minecraft:air")?;
    let mut blocks = Vec::new();
    for dz in -2..=2 {
        for dx in -2..=2 {
            for dy in -1..3 {
                let at = BlockPos::new(x + dx, y - 1 + dy, z + dz);
                let state = if dy < 0 { obsidian } else { air };
                if ctx.block(world, at)? != Some(state) {
                    blocks.push((at, state));
                }
            }
        }
    }
    ctx.set_blocks(world, &blocks, true)
}
