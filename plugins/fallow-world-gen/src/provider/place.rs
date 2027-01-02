//! `/place structure` and `/place jigsaw`: one start, placed into the running world's
//! chunks.
//!
//! `ponytail:` the plot holds plains as its biome. Upgrade path: the biomes of the chunks.

use alloc::string::String;
use alloc::string::ToString as _;
use alloc::vec::Vec;
use orewyn::chunks::ChunkPos;
use orewyn::chunks::behaviour::{BlockView, Built, JigsawStart};
use orewyn::chunks::provider::WorldCtx;

use super::VanillaGenerator;
use crate::data::DataError;
use crate::features::feature::Ctx;
use crate::features::plot::Plot;
use crate::features::{Library, library_of};
use crate::math::java;
use crate::random::WorldgenRandom;
use crate::structure::{BBox, Start, place_in_chunk};

impl VanillaGenerator {
    /// The corners of the chunks that [`Self::place`] reads and writes.
    pub(super) fn area(
        &self,
        world: &WorldCtx,
        structure: &str,
        at: [i32; 3],
    ) -> Result<Option<(ChunkPos, ChunkPos)>, String> {
        self.with_start(world, structure, at, |start, _, _| Ok(area_of(start)))
    }

    pub(crate) fn place(
        &self,
        world: &WorldCtx,
        structure: &str,
        at: [i32; 3],
        view: &dyn BlockView,
    ) -> Result<Option<Built>, String> {
        let library = library_of(&self.dir).map_err(|e| e.to_string())?;
        self.with_start(world, structure, at, |start, salt, failed| {
            self.built(&library, start, salt, world.seed, view)
                .map_err(failed)
        })
    }

    /// What grows from a jigsaw pool; `None` for a pool or a jigsaw that is not there.
    pub(crate) fn jigsaw(
        &self,
        world: &WorldCtx,
        order: &JigsawStart<'_>,
        view: &dyn BlockView,
    ) -> Result<Option<Built>, String> {
        let library = library_of(&self.dir).map_err(|e| e.to_string())?;
        let failed = |e: DataError| format!("{}: {e}", self.stem.id);
        self.with_local(world.seed, true, |local| {
            let structures = local.structures.as_ref().ok_or("no structures")?;
            let start = structures
                .jigsaw_anywhere(local.world.borrow().terrain(), order)
                .map_err(failed)?;
            let Some(start) = start else {
                return Ok(None);
            };
            self.built(&library, &start, (0, 0), world.seed, view)
                .map_err(failed)
        })?
    }

    /// Runs `f` on the start of `structure` in the chunk of `at`, if one starts there.
    fn with_start<T>(
        &self,
        world: &WorldCtx,
        structure: &str,
        at: [i32; 3],
        f: impl FnOnce(
            &Start,
            (usize, usize),
            &dyn Fn(DataError) -> String,
        ) -> Result<Option<T>, String>,
    ) -> Result<Option<T>, String> {
        let catalog = self.catalog()?;
        let index = catalog
            .structure(structure)
            .ok_or_else(|| format!("There is no structure with type \"{structure}\""))?;
        let def = &catalog.structures[index];
        let centre = ChunkPos::of_block(at[0], at[2]);
        let failed = |e: DataError| format!("{}: {e}", self.stem.id);
        // As vanilla, a world without structures can have one placed.
        self.with_local(world.seed, true, |local| {
            let structures = local.structures.as_ref().ok_or("no structures")?;
            let start = structures
                .start_anywhere(local.world.borrow().terrain(), index, (centre.x, centre.z))
                .map_err(failed)?;
            let Some(start) = start else {
                return Ok(None);
            };
            f(&start, (def.step_index, def.step), &failed)
        })?
    }

    /// The blocks of `start` over the running world; `None` for a start without pieces.
    fn built(
        &self,
        library: &Library,
        start: &Start,
        (index, step): (usize, usize),
        seed: i64,
        view: &dyn BlockView,
    ) -> Result<Option<Built>, DataError> {
        let Some((low, high)) = area_of(start) else {
            return Ok(None);
        };
        let dimension = self.stem.dimension;
        let chunks: Vec<ChunkPos> = (low.x..=high.x)
            .flat_map(|x| (low.z..=high.z).map(move |z| ChunkPos { x, z }))
            .collect();
        let loaded = |c: &ChunkPos| view.state([c.x * 16, dimension.min_y, c.z * 16]).is_some();
        if !chunks.iter().all(loaded) {
            return Ok(Some(Built {
                unloaded: true,
                ..Built::default()
            }));
        }
        // ponytail: every chunk of the box gets room for its whole height, 2 bytes a block,
        // and a block that the pieces read brings a placement of all of them again. Upgrade
        // path: room for the sections that are asked for, and one placement for each chunk.
        let extent = (dimension.min_y, dimension.height);
        let centre = ChunkPos {
            x: start.chunk.0,
            z: start.chunk.1,
        };
        let of = chunks.iter().copied();
        let mut plot = Plot::new(view, library, extent, (centre, of));
        plot.outside_decoration(seed);
        plot.place(|region| {
            let mut random = WorldgenRandom::new(0);
            chunks.iter().try_for_each(|chunk| {
                // As the decoration of the chunk seeds it, so that a start placed where the
                // world generated one has the same blocks.
                let decoration = random.set_decoration_seed(seed, chunk.x * 16, chunk.z * 16);
                random.set_feature_seed(decoration, java::count(index), java::count(step));
                let mut ctx = Ctx {
                    region: &mut *region,
                    random: &mut random,
                    lib: library,
                };
                place_in_chunk(start, &mut ctx, (chunk.x, chunk.z))
            })
        })?;
        Ok(Some(plot.built()))
    }
}

/// The chunk corners of the pieces of `start`; `None` for a start without pieces.
fn area_of(start: &Start) -> Option<(ChunkPos, ChunkPos)> {
    let all = start.piece_boxes().reduce(BBox::union)?;
    let corner = |p: [i32; 3]| ChunkPos::of_block(p[0], p[2]);
    Some((corner(all.min), corner(all.max)))
}
