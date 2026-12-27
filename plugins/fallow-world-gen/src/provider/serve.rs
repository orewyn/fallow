//! Serves chunks as the instance does, over chunks kept in memory: the steps of the plan, a
//! writing step in x then z order. The spawn search walks such chunks, and the tests compare
//! them with vanilla.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::provider::{NeighbourRef, WorldCtx, WorldGenerator as _};
use orewyn::chunks::{Chunk, ChunkPos, Formats, Status, Strategy};

use super::VanillaGenerator;
use super::half_made::half_made;

/// The chunks of one world, made as they are asked for.
pub struct Served<'a> {
    generator: &'a VanillaGenerator,
    /// The generator of the world's preset or old chunks, when that is another one.
    other: Option<Arc<VanillaGenerator>>,
    world: &'a WorldCtx,
    chunks: BTreeMap<(i32, i32), Chunk>,
}

/// The chunks within `radius` of one of `wanted`, in x then z order.
fn around(wanted: &[(i32, i32)], radius: i32) -> BTreeSet<(i32, i32)> {
    let span = -radius..=radius;
    wanted
        .iter()
        .flat_map(|&(x, z)| {
            let span = span.clone();
            (span.clone()).flat_map(move |dx| span.clone().map(move |dz| (x + dx, z + dz)))
        })
        .collect()
}

impl<'a> Served<'a> {
    /// A world with no chunks yet.
    #[must_use]
    pub fn new(generator: &'a VanillaGenerator, world: &'a WorldCtx) -> Self {
        Self {
            generator,
            other: generator.of(world),
            world,
            chunks: BTreeMap::new(),
        }
    }

    fn generator(&self) -> &VanillaGenerator {
        self.other.as_deref().unwrap_or(self.generator)
    }

    /// Serves the chunks of `wanted`, as one request for all of them, and returns them in the
    /// order of `wanted`.
    ///
    /// # Errors
    /// When a step fails.
    pub fn serve(&mut self, wanted: &[(i32, i32)]) -> Result<Vec<Chunk>, String> {
        for pos in around(wanted, 2) {
            self.ensure(pos)?;
        }
        for (status, radius) in [(Status::Features, 1), (Status::Full, 0)] {
            for pos in around(wanted, radius) {
                if self.chunks.get(&pos).is_some_and(|c| c.status < status) {
                    self.step(pos, status)?;
                }
            }
        }
        Ok((wanted.iter())
            .filter_map(|pos| self.chunks.get(pos).cloned())
            .collect())
    }

    /// The chunk at `pos` as its terrain step or its storage leaves it.
    ///
    /// # Errors
    /// When the terrain step fails.
    pub fn ensure(&mut self, pos: (i32, i32)) -> Result<&Chunk, String> {
        if !self.chunks.contains_key(&pos) {
            let made = if let Some(old) = self.generator().old_chunk(pos) {
                let mut chunk = old.chunk.clone();
                if !half_made(&old) {
                    chunk.status = Status::Full;
                }
                chunk
            } else {
                let empty = self.generator().empty(pos)?;
                let (world, status) = (self.world, Status::Carvers);
                self.generator().generate(world, empty, status, &[])?
            };
            self.chunks.insert(pos, made);
        }
        self.chunks
            .get(&pos)
            .ok_or_else(|| String::from("no chunk"))
    }

    fn step(&mut self, (cx, cz): (i32, i32), status: Status) -> Result<(), String> {
        let chunk = self.ensure((cx, cz))?.clone();
        let mut near = Vec::new();
        for (dx, dz) in (-1..=1).flat_map(|dx| (-1..=1).map(move |dz| (dx, dz))) {
            if (dx, dz) != (0, 0) {
                let pos = (cx + i32::from(dx), cz + i32::from(dz));
                near.push((dx, dz, self.ensure(pos)?.clone()));
            }
        }
        let near: Vec<NeighbourRef<'_>> = near
            .iter()
            .map(|(dx, dz, chunk)| NeighbourRef {
                dx: *dx,
                dz: *dz,
                chunk,
            })
            .collect();
        let made = self
            .generator()
            .generate_around(self.world, chunk, status, &near)?;
        for chunk in made {
            self.chunks.insert((chunk.pos.x, chunk.pos.z), chunk);
        }
        Ok(())
    }
}

impl VanillaGenerator {
    /// The chunk at `pos` before its first step.
    fn empty(&self, (x, z): (i32, i32)) -> Result<Chunk, String> {
        let formats = Formats {
            blocks: Strategy::Blocks {
                global_bits: self.blocks.global_bits(),
            },
            biomes: Strategy::Biomes {
                global_bits: self.biomes.global_bits(),
            },
        };
        let air = self.blocks.state_id("minecraft:air", &[]).ok_or("no air")?;
        let dimension = self.stem.dimension;
        Ok(Chunk::empty(ChunkPos { x, z }, dimension, formats, air, 0))
    }
}
