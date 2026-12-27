//! The served chunk with its features: its terrain, and what the decorations of the 3 by 3
//! chunks around it changed in it, in the chunk model.

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::Chunk;

use super::half_made::half_made;
use super::served::{region_blocks, served_heightmaps};
use super::{Local, VanillaGenerator, convert, order, saved};
use crate::features::{ChunkChanges, ChunkData, Decoration, PackedChunk};

/// Decorations by the chunk that each decorated.
type Decorations = Vec<((i32, i32), Arc<Decoration>)>;

/// The chunks beside `pos` that the marks of `changed` at its borders look into.
fn beside<'a>(
    changed: impl Iterator<Item = &'a ChunkChanges>,
    (cx, cz): (i32, i32),
) -> BTreeSet<(i32, i32)> {
    let step = |v: i32| match v & 15 {
        0 => Some(-1),
        15 => Some(1),
        _ => None,
    };
    changed
        .flat_map(ChunkChanges::marks)
        .flat_map(|&[x, _, z]| {
            let west_east = step(x).map(|d| (cx + d, cz));
            west_east.into_iter().chain(step(z).map(|d| (cx, cz + d)))
        })
        .collect()
}

/// What `decorations` changed in the chunk at `pos`, in their order.
fn changes(decorations: &Decorations, pos: (i32, i32)) -> impl Iterator<Item = &ChunkChanges> {
    decorations
        .iter()
        .filter_map(move |(at, d)| d.of((pos.0 - at.0, pos.1 - at.1)))
}

impl VanillaGenerator {
    /// Fills `chunk` with the terrain, features, biomes and heightmaps of its position.
    pub(super) fn decorated_into(
        &self,
        seed: i64,
        structures: bool,
        chunk: &mut Chunk,
    ) -> Result<(), String> {
        self.with_local(seed, structures, |local| {
            self.decorate_local(local, structures, chunk)
        })?
    }

    /// The chunk at `pos` as the terrain step leaves it.
    pub(super) fn undecorated(
        &self,
        local: &Local,
        structures: bool,
        pos: (i32, i32),
    ) -> Result<ChunkData, String> {
        if let Some(old) = self.old_chunk(pos) {
            return Ok(local.world.borrow().stored(&old.chunk));
        }
        let packed = self.packed(local, structures, pos)?;
        let states = local.world.borrow_mut().spare_states();
        Ok(packed.unpack(states))
    }

    /// The terrain of the chunk at `pos`, which the current version generates.
    pub(super) fn packed(
        &self,
        local: &Local,
        structures: bool,
        pos: (i32, i32),
    ) -> Result<Arc<PackedChunk>, String> {
        let key = (local.seed, structures, pos);
        self.terrain.get_or_make(&local.share, key, || {
            let world = local.world.borrow();
            let terrain = world.terrain();
            let around = self.shaping(local, terrain, pos)?;
            let (buffer, biomes) = terrain
                .generate_bearded(pos.0, pos.1, around.beard.as_ref())
                .map_err(|e| format!("{} chunk {} {}: {e}", self.stem.id, pos.0, pos.1))?;
            Ok(PackedChunk::new(&world.undecorated(pos, &buffer, biomes)))
        })
    }

    /// The decorations of the chunks `of`, in the order of `of`.
    fn decorations(
        &self,
        local: &Local,
        structures: bool,
        of: Vec<(i32, i32)>,
    ) -> Result<Decorations, String> {
        of.into_iter()
            .map(|pos| Ok((pos, self.decoration(local, structures, pos)?)))
            .collect()
    }

    /// What decorating the chunk at `pos` changes. It depends on the decorations that come
    /// before it around it, and so on those before them; each is made once.
    pub(super) fn decoration(
        &self,
        local: &Local,
        structures: bool,
        pos: (i32, i32),
    ) -> Result<Arc<Decoration>, String> {
        let key = (local.seed, structures, pos);
        self.decorations.get_or_make(&local.share, key, || {
            if self.old_chunk(pos).is_some_and(|old| !half_made(&old)) {
                return Ok(Decoration::none());
            }
            let earlier = self.decorations(local, structures, order::before(pos))?;
            // Before the chunks are unpacked, so that they take the buffers of the last ones.
            local.world.borrow_mut().clear();
            let around = self.terrains(local, structures, order::writers(pos))?;
            let mut world = local.world.borrow_mut();
            // Again under the lock that loads and records: the generators of one world and
            // thread share this state, and may have decorated in it since.
            world.clear();
            for (at, terrain) in around {
                world.load(at, terrain, changes(&earlier, at));
            }
            world
                .record(pos.0, pos.1)
                .map_err(|e| format!("{} chunk {} {}: {e}", self.stem.id, pos.0, pos.1))
        })
    }

    fn decorate_local(
        &self,
        local: &Local,
        structures: bool,
        chunk: &mut Chunk,
    ) -> Result<(), String> {
        let id = self.stem.id;
        let pos = (chunk.pos.x, chunk.pos.z);
        let (cx, cz) = pos;
        self.share_work(local, structures, order::writers(pos))?;
        let writers = self.decorations(local, structures, order::writers(pos))?;
        local.world.borrow_mut().clear();
        let terrain = self.undecorated(local, structures, pos)?;
        let beside = self.terrains(local, structures, beside(changes(&writers, pos), pos))?;
        let mut world = local.world.borrow_mut();
        // As in [`Self::decoration`].
        world.clear();
        world.load(pos, terrain, changes(&writers, pos));
        // ponytail: a chunk beside this one gets the decorations that also write into this one,
        // not its other writers, so a support that only those place is missed. Upgrade path:
        // decorate the 5 by 5 chunks around before promotion, as vanilla does.
        for (at, terrain) in beside {
            world.load(at, terrain, changes(&writers, at));
        }
        world.promote(pos);
        let air = self.blocks.state_id("minecraft:air", &[]).ok_or("no air")?;
        let extent = chunk.dimension;
        let heights = extent.min_y..=extent.min_y + extent.height - 1;
        let data = world
            .region()
            .chunk(pos)
            .ok_or_else(|| format!("{id}: chunk {cx} {cz} was not generated"))?;
        region_blocks(chunk, heights, air, &world, data)?;
        convert::biomes(chunk, data.biomes(), &self.biomes)?;
        saved::block_entities(chunk, data);
        served_heightmaps(chunk, &mut world, pos)
            .ok_or_else(|| format!("{id}: no heights for chunk {cx} {cz}"))?;
        let data = world
            .region()
            .chunk(pos)
            .ok_or_else(|| format!("{id}: chunk {cx} {cz} was not generated"))?;
        // The structure data of this chunk is saved with it, whether or not its terrain is kept.
        chunk.opaque.clear();
        if let Some(near) = self.saved(local, world.terrain(), pos, Some(data))? {
            saved::structures(chunk, &near)?;
        }
        saved::entities(chunk, data)?;
        if let Some(old) = self.old_chunk(pos).filter(|old| half_made(old)) {
            self.border_ticks(world.region(), &old, chunk);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use alloc::collections::BTreeSet;

    use super::{ChunkData, beside};
    use crate::biome::ChunkBiomes;

    /// A served chunk is promoted alone, so a mark at its border needs the chunk beside it.
    #[test]
    fn a_mark_at_a_border_names_the_chunk_beside_it() {
        let biomes = ChunkBiomes::new((1, 1), (0, 16), 0, |_, _, _| "minecraft:plains".into());
        let before = ChunkData::new(vec![0; 4096], biomes.into());
        let mut after = before;
        let mark = after.begin();
        after
            .post_process
            .extend([[16, 3, 20], [20, 3, 31], [24, 3, 24]]);
        let changes = after.finish(mark);
        let found = beside(core::iter::once(&changes), (1, 1));
        assert_eq!(found, BTreeSet::from([(0, 1), (1, 2)]));
    }
}
