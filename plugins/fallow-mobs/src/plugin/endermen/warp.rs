//! The spot that an enderman teleports to, read from the blocks below each try.

use fallow_mobs::{Cell, landing, random_spot, toward_spot};
use orewyn::chunks::ticks::TickRandom;
use orewyn::prelude::*;

/// The cells that it needs above the ground, and how far below a spot it looks.
const TALL: usize = 3;
const DEPTH: i32 = 32;
/// The block tags that hold it, and that it never teleports onto.
const HOLDS: &str = "minecraft:entities_can_teleport_to";
const SHUNNED: &str = "minecraft:enderman_does_not_teleport_to";

fn cell(ctx: &mut Ctx, world: WorldHandle, state: BlockState) -> Result<Cell, Error> {
    let full = ctx.block_state_name(state)?;
    let name = full.split('[').next().unwrap_or(&full);
    if ["minecraft:water", "minecraft:lava"].contains(&name) || full.contains("waterlogged=true") {
        return Ok(Cell::Liquid);
    }
    if ctx.block_tagged(name, SHUNNED)? {
        return Ok(Cell::Shunned);
    }
    let holds = ctx.has_collision(world, state)? && ctx.block_tagged(name, HOLDS)?;
    Ok(if holds { Cell::Ground } else { Cell::Open })
}

/// A place for its feet below a spot that is random, or towards `toward`. It tries `tries`
/// spots.
pub(super) fn find(
    ctx: &mut Ctx,
    world: WorldHandle,
    feet: Vec3,
    toward: Option<Vec3>,
    tries: u32,
    random: &mut TickRandom,
) -> Result<Option<Vec3>, Error> {
    for _ in 0..tries {
        let spot = match toward {
            Some(eye) => toward_spot(feet, eye, random),
            None => random_spot(feet, random),
        };
        let at = orewyn::mobs::block_of(spot);
        let top = at.y + i32::try_from(TALL).unwrap_or_default();
        let column: Vec<BlockPos> = (0..=DEPTH + 3)
            .map(|down| BlockPos {
                y: top - down,
                ..at
            })
            .collect();
        let mut cells = Vec::with_capacity(column.len());
        for state in ctx.blocks(world, &column)? {
            // A chunk that is not loaded is no place to go.
            let Some(state) = state else {
                break;
            };
            cells.push(cell(ctx, world, state)?);
        }
        if let Some(index) = landing(&cells, TALL) {
            let y = column.get(index).map(|b| b.y);
            return Ok(y.map(|y| Vec3::new(spot.x, f64::from(y), spot.z)));
        }
    }
    Ok(None)
}
