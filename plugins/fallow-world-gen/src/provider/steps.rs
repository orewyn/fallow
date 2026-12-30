//! The three steps of a served chunk (ADR-0032): terrain, then decoration, which also writes
//! into the 8 chunks around, then the finishing step, once all 9 around it are decorated.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use orewyn::chunks::provider::NeighbourRef;
use orewyn::chunks::{Chunk, ChunkPos, Status, StatusPlan, Step};

use super::carried::{carried, keep};
use super::half_made::half_made;
use super::served::{region_blocks, served_heightmaps};
use super::ticks::fluid_ticks;
use super::{Local, VanillaGenerator, convert, saved};
use crate::features::{ChunkChanges, ChunkData, FeatureWorld};

/// Terrain and carvers, decoration, finishing.
pub(crate) fn plan() -> StatusPlan {
    let step = |status, radius, needs, writes| Step {
        status,
        radius,
        needs,
        writes,
    };
    let steps = vec![
        step(Status::Carvers, 0, Status::Empty, false),
        step(Status::Features, 1, Status::Carvers, true),
        step(Status::Full, 1, Status::Features, false),
    ];
    // The steps rise and only need what is made before them, so the plan is always good.
    StatusPlan::new(steps).unwrap_or_else(|_| StatusPlan::single(Status::Features))
}

/// The chunks beside `pos` that the marks at its borders look into.
fn beside(marks: &[[i32; 3]], (cx, cz): (i32, i32)) -> Vec<(i32, i32)> {
    let step = |v: i32| match v & 15 {
        0 => Some(-1),
        15 => Some(1),
        _ => None,
    };
    let mut out: Vec<(i32, i32)> = marks
        .iter()
        .flat_map(|&[x, _, z]| {
            let west_east = step(x).map(|d| (cx + d, cz));
            west_east.into_iter().chain(step(z).map(|d| (cx, cz + d)))
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn stored(world: &mut FeatureWorld, chunk: &Chunk) -> Result<ChunkData, String> {
    let bytes = carried(chunk)?;
    let (x, z) = (chunk.pos.x, chunk.pos.z);
    world
        .stored(chunk, bytes.as_deref())
        .ok_or_else(|| format!("chunk {x} {z}: what it carries does not read"))
}

/// Writes the blocks of `changes` into `chunk`.
fn write_blocks(chunk: &mut Chunk, changes: &ChunkChanges) {
    let (x0, z0) = (chunk.pos.x * 16, chunk.pos.z * 16);
    let min_y = chunk.dimension.min_y;
    for &(index, state) in changes.states() {
        let index = i32::try_from(index).unwrap_or(0);
        let (x, z) = (x0 + (index & 15), z0 + ((index >> 4) & 15));
        chunk.set_block(x, min_y + (index >> 8), z, state);
    }
}

impl VanillaGenerator {
    /// Fills `chunk` with the terrain, biomes and heightmaps of its position.
    pub(super) fn terrain_into(&self, local: &Local, chunk: &mut Chunk) -> Result<(), String> {
        let pos = (chunk.pos.x, chunk.pos.z);
        let failed = |e| format!("{} chunk {} {}: {e}", self.stem.id, pos.0, pos.1);
        let mut world = local.world.borrow_mut();
        world.clear();
        let around = self.shaping(local, world.terrain(), pos)?;
        let (buffer, biomes) = world
            .terrain()
            .generate_bearded(pos.0, pos.1, around.beard.as_ref())
            .map_err(failed)?;
        let data = world.undecorated(pos, &buffer, biomes);
        let air = self.blocks.state_id("minecraft:air", &[]).ok_or("no air")?;
        let extent = chunk.dimension;
        let heights = extent.min_y..=extent.min_y + extent.height - 1;
        region_blocks(chunk, heights, air, &world, &data)?;
        convert::biomes(chunk, data.biomes(), &self.biomes)?;
        chunk.prime_heightmaps(&self.blocks);
        chunk.opaque.make_mut().clear();
        if let Some(near) = self.saved(local, world.terrain(), pos, None)? {
            saved::structures(chunk, &near)?;
        }
        keep(chunk, &data)
    }

    /// Decorates each of `centres`, in this order, over the chunks of `region`, which are the
    /// centres and the chunks around them. Gives back the centres and each other chunk that a
    /// decoration changed, but none that is finished.
    pub(super) fn decorate_tile(
        &self,
        local: &Local,
        region: &[&Chunk],
        centres: &[ChunkPos],
    ) -> Result<Vec<Chunk>, String> {
        let mut world = local.world.borrow_mut();
        world.clear();
        for chunk in region {
            let data = stored(&mut world, chunk)?;
            world.load((chunk.pos.x, chunk.pos.z), data);
        }
        let mut done = Vec::new();
        for centre in centres {
            let made = world
                .record(centre.x, centre.z)
                .map_err(|e| format!("{} chunk {} {}: {e}", self.stem.id, centre.x, centre.z))?;
            done.push((*centre, made));
        }
        let mut out = Vec::new();
        for before in region {
            let pos = before.pos;
            let changes: Vec<&ChunkChanges> = done
                .iter()
                .filter_map(|(from, made)| made.of((pos.x - from.x, pos.z - from.z)))
                .filter(|changes| !changes.is_empty())
                .collect();
            let centre = centres.contains(&pos);
            if !centre && (changes.is_empty() || before.status >= Status::Full) {
                continue;
            }
            let mut made = (*before).clone();
            for changes in changes {
                write_blocks(&mut made, changes);
            }
            if centre {
                made.status = Status::Features;
            }
            let data = world.region().chunk((pos.x, pos.z));
            keep(&mut made, data.ok_or("a chunk was not loaded")?)?;
            out.push(made);
        }
        Ok(out)
    }

    /// Updates the blocks that generation marked in `chunk`, and gives it its final
    /// heightmaps, block entities, entities and structure data.
    pub(super) fn finish_step(
        &self,
        local: &Local,
        mut chunk: Chunk,
        neighbours: &[NeighbourRef<'_>],
    ) -> Result<Chunk, String> {
        let pos = (chunk.pos.x, chunk.pos.z);
        let missing = || format!("{}: chunk {} {} was not loaded", self.stem.id, pos.0, pos.1);
        let mut world = local.world.borrow_mut();
        world.clear();
        let data = stored(&mut world, &chunk)?;
        let marks = data.post_process.clone();
        let marked = beside(&marks, pos);
        world.load(pos, data);
        for near in neighbours.iter().map(|n| n.chunk) {
            let at = (near.pos.x, near.pos.z);
            if marked.binary_search(&at).is_ok() {
                let data = stored(&mut world, near)?;
                world.load(at, data);
            }
        }
        write_blocks(&mut chunk, &world.promote(pos).ok_or_else(missing)?);
        fluid_ticks(&world.region().shared.registry, &marks, &mut chunk);
        let data = world.region().chunk(pos).ok_or_else(missing)?;
        saved::block_entities(&mut chunk, data);
        served_heightmaps(&mut chunk, &mut world, pos).ok_or_else(missing)?;
        let data = world.region().chunk(pos).ok_or_else(missing)?;
        chunk.opaque.make_mut().clear();
        if let Some(near) = self.saved(local, world.terrain(), pos, Some(data))? {
            saved::structures(&mut chunk, &near)?;
        }
        saved::entities(&mut chunk, data)?;
        if let Some(old) = self.old_chunk(pos).filter(|old| half_made(old)) {
            self.border_ticks(world.region(), &old, &mut chunk);
        }
        Ok(chunk)
    }
}

#[cfg(test)]
mod tests {
    use super::{beside, plan};

    /// A served chunk is promoted alone, so a mark at its border needs the chunk beside it.
    #[test]
    fn a_mark_at_a_border_names_the_chunk_beside_it() {
        let marks = [[16, 3, 20], [20, 3, 31], [24, 3, 24]];
        assert_eq!(beside(&marks, (1, 1)), [(0, 1), (1, 2)]);
    }

    #[test]
    fn a_plan_has_three_steps() {
        assert_eq!(plan().steps().len(), 3);
    }
}
