//! `ChunkTerrainBuilder.fillColumn`: turns a noise column into blocks.

use super::aquifer::Aquifer;
use super::buffer::ChunkBuffer;
use super::material::{MaterialContext, RuleEvaluator};
use super::{Block, Cell, NoiseColumn};
use crate::carver::CarvingMask;
use crate::math::java;

/// `block.is(BlockTags.UNCARVABLE)`.
// ponytail: the tag is bedrock only in 26.4.1. Upgrade path: read `tags/block/uncarvable.json`.
fn uncarvable(block: Block) -> bool {
    block.is("minecraft:bedrock")
}

/// Fills the column at `(block_x, block_z)` from `column`, as vanilla's `fillColumn` does.
#[allow(clippy::too_many_arguments, reason = "vanilla's own signature")]
// complexity: 49, from before the limit (#1446)
pub fn fill_column(
    chunk: &mut ChunkBuffer,
    column: &NoiseColumn,
    block_x: i32,
    block_z: i32,
    carving: Option<&CarvingMask>,
    aquifer: &mut Aquifer,
    ctx: &mut MaterialContext,
    rules: &mut dyn RuleEvaluator,
) {
    ctx.update_xz(
        block_x,
        block_z,
        column.surface_gradient_x,
        column.surface_gradient_z,
    );
    let mut solid_above = 0;
    let mut fluid_height = i32::MIN;
    let mut next_ceiling = i32::MAX;
    let mut carved_top = false;
    let (lx, lz) = (block_x & 15, block_z & 15);
    // Most columns are carved nowhere, so no block of theirs needs to ask.
    let carving = carving.filter(|m| m.may_carve_column(lx, lz));
    let is_carved = |y| carving.is_some_and(|m| m.is_carved(lx, y, lz));
    let (min_y, max_y) = (chunk.min_y(), chunk.max_y());
    let cells = &column.cells[..java::index(column.top_index_y + 1)];
    for (index, cell) in cells.iter().enumerate().rev() {
        let y = java::count(index);
        let block_y = column.block_y(index);
        let in_range = block_y >= min_y && block_y <= max_y;
        if cell.is_plain_air() {
            solid_above = 0;
            fluid_height = i32::MIN;
            carved_top &= is_carved(block_y);
        } else if let Cell::Block(fluid) = cell {
            if fluid_height == i32::MIN {
                fluid_height = block_y + 1;
            }
            if in_range {
                chunk.set(block_x, block_y, block_z, *fluid);
                if column.fluid_updates[index] {
                    chunk.mark(block_x, block_y, block_z);
                }
            }
            carved_top &= is_carved(block_y);
        } else {
            if y <= next_ceiling {
                next_ceiling = column.ceiling_below_index(index);
            }
            solid_above += 1;
            if !in_range {
                continue;
            }
            let below = y - next_ceiling + 1;
            ctx.update_y(solid_above, below, fluid_height, block_y);
            let mut block = rules.try_apply(ctx, block_x, block_y, block_z);
            if is_carved(block_y) && !block.as_ref().is_some_and(|b| uncarvable(*b)) {
                match aquifer.compute_substance(block_x, block_y, block_z, 0.0) {
                    c if c.is_plain_air() => {
                        carved_top |= solid_above == 1;
                        continue;
                    }
                    Cell::Block(b) => {
                        carved_top |= solid_above == 1;
                        chunk.set(block_x, block_y, block_z, b);
                        if aquifer.should_schedule_fluid_update() {
                            chunk.mark(block_x, block_y, block_z);
                        }
                        continue;
                    }
                    Cell::Solid => {}
                }
            }
            if carved_top {
                if block.as_ref().is_some_and(|b| b.is("minecraft:dirt")) {
                    ctx.update_y(1, below, fluid_height, block_y);
                    block = rules.try_apply(ctx, block_x, block_y, block_z);
                }
                carved_top = false;
            }
            if let Some(b) = block {
                if b.has_fluid() {
                    chunk.mark(block_x, block_y, block_z);
                }
                chunk.set(block_x, block_y, block_z, b);
            }
        }
    }
}
