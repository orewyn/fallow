//! [`VanillaGenerator`] as `orewyn:world-gen/api`.

use alloc::borrow::ToOwned as _;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::behaviour::{BlockView, Built};
use orewyn::chunks::provider::{Found, NeighbourRef, OldChunks, Sought, WorldCtx, WorldGenerator};
use orewyn::chunks::{BlockPos, Chunk, ChunkPos, Preset, Status, StatusPlan, Step};

use super::{LOCAL, VanillaGenerator, spawn, steps};
use crate::stem::Stem;

impl WorldGenerator for VanillaGenerator {
    fn dimension_types(&self, world: &WorldCtx) -> Result<Vec<String>, String> {
        self.check_preset(&world.preset)?;
        Ok(vec![self.stem.dimension_type.to_owned()])
    }

    fn use_storage(&self, world: &WorldCtx, storage: Arc<dyn OldChunks>) {
        self.blend(world, storage);
    }

    fn plan(&self, _: &WorldCtx) -> StatusPlan {
        steps::plan()
    }

    fn animals(&self, world: &WorldCtx) -> bool {
        // A flat world places none, and the noise settings of the End disable it.
        !matches!(world.preset, Preset::Flat(_)) && self.stem.id != Stem::END.id
    }

    fn generate(
        &self,
        world: &WorldCtx,
        chunk: Chunk,
        status: Status,
        neighbours: &[NeighbourRef<'_>],
    ) -> Result<Chunk, String> {
        let pos = chunk.pos;
        let made = self.generate_around(world, chunk, status, neighbours)?;
        made.into_iter()
            .find(|made| made.pos == pos)
            .ok_or_else(|| String::from("no chunk"))
    }

    fn generate_around(
        &self,
        world: &WorldCtx,
        mut chunk: Chunk,
        status: Status,
        neighbours: &[NeighbourRef<'_>],
    ) -> Result<Vec<Chunk>, String> {
        if let Some(other) = self.of(world) {
            return other.generate_around(world, chunk, status, neighbours);
        }
        let (seed, structures) = (world.seed, world.structures);
        self.with_local(seed, structures, |local| {
            let mut made = match status {
                Status::Features => {
                    let near = neighbours.iter().map(|n| n.chunk);
                    let region: Vec<&Chunk> = core::iter::once(&chunk).chain(near).collect();
                    return self.decorate_tile(local, &region, &[chunk.pos]);
                }
                Status::Full => self.finish_step(local, chunk, neighbours)?,
                _ => {
                    self.terrain_into(local, &mut chunk)?;
                    chunk
                }
            };
            made.status = status;
            Ok(vec![made])
        })?
    }

    fn generate_tile(
        &self,
        world: &WorldCtx,
        region: &[&Chunk],
        centres: &[ChunkPos],
        step: Step,
    ) -> Result<Vec<Chunk>, String> {
        if step.status != Status::Features {
            return Err(String::from("only decoration comes in tiles"));
        }
        if let Some(other) = self.of(world) {
            return other.generate_tile(world, region, centres, step);
        }
        self.with_local(world.seed, world.structures, |local| {
            self.decorate_tile(local, region, centres)
        })?
    }

    fn find(
        &self,
        world: &WorldCtx,
        sought: Sought<'_>,
        from: BlockPos,
    ) -> Result<Option<Found>, String> {
        if let Some(other) = self.of(world) {
            return other.find(world, sought, from);
        }
        match sought {
            Sought::Structure(name) => self.find_structure(world, name, from.into()),
            Sought::Biome(name) => self.find_biome(world, name, from.into()),
        }
    }

    fn locate_structure(
        &self,
        world: &WorldCtx,
        structure: &str,
        from: BlockPos,
        radius: i32,
    ) -> Result<Option<BlockPos>, String> {
        if let Some(other) = self.of(world) {
            return other.locate_structure(world, structure, from, radius);
        }
        Ok(self
            .locate(world, structure, from.into(), radius)?
            .map(BlockPos::from))
    }

    fn place_area(
        &self,
        world: &WorldCtx,
        structure: &str,
        at: BlockPos,
    ) -> Result<Option<(ChunkPos, ChunkPos)>, String> {
        if let Some(other) = self.of(world) {
            return other.place_area(world, structure, at);
        }
        self.area(world, structure, at.into())
    }

    fn place_structure(
        &self,
        world: &WorldCtx,
        structure: &str,
        at: BlockPos,
        view: &dyn BlockView,
    ) -> Result<Option<Built>, String> {
        if let Some(other) = self.of(world) {
            return other.place_structure(world, structure, at, view);
        }
        self.place(world, structure, at.into(), view)
    }

    fn spawn(&self, world: &WorldCtx) -> Option<BlockPos> {
        if let Some(other) = self.of(world) {
            return other.spawn(world);
        }
        let found = spawn::find(self, world);
        // The search runs once, on the thread that starts the instance and not on a worker:
        // its generator would stay for the life of the process with nothing to make.
        LOCAL.lock().remove(&self.key(world.seed, world.structures));
        match found {
            Ok(found) => found.map(|(x, y, z)| BlockPos::new(x, y, z)),
            Err(e) => {
                tracing::error!(
                    minecraft.world.id = %self.stem.id,
                    exception.message = %e,
                    "the spawn search failed"
                );
                None
            }
        }
    }
}
