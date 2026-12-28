//! Terrain chunks and their decoration, for the parity check and for callers
//! that generate whole areas.

use crate::fs::{Path, PathBuf};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use super::decorate::Decorator;
use super::library::Library;
use super::promote::promote;
use super::region::{ChunkData, Region, Shared};
use super::registry::{Narrow, State, StateRegistry};
use crate::biome::{ChunkBiomes, add_distinct};
use crate::data::{DataError, WorldgenData};
use crate::structure::{Beardifier, WorldStructures};
use crate::terrain::{ChunkBuffer, TerrainGenerator};

pub mod alone;
mod new;
mod undecorated;

/// The 3 by 3 chunks around a chunk, in the order in which an instance decorates them for that
/// chunk alone: tiles of 2 by 2 from the north-west, and x then z in a tile.
const LONE: [(i32, i32); 9] = [
    (-1, -1),
    (-1, 0),
    (0, -1),
    (0, 0),
    (-1, 1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

/// The library of each data directory: the block states, the tags and the features read so
/// far depend only on the files, so the worlds of every worker and seed share them.
static LIBRARIES: crate::shared::Shared<PathBuf, Library> = crate::shared::Shared::new();

/// The library of a data directory, read once for every user of it.
///
/// # Errors
/// When the data is missing or malformed.
pub fn library_of(vanilla_dir: &Path) -> Result<Arc<Library>, DataError> {
    LIBRARIES.get(&vanilla_dir.to_path_buf(), || {
        read_library(vanilla_dir, |_| None)
    })
}

/// A library of its own, with the block tags as [`Tags::follow`](super::Tags::follow) takes
/// them from `merged`.
///
/// # Errors
/// When the data is missing or malformed.
pub(crate) fn read_library(
    vanilla_dir: &Path,
    merged: impl FnMut(&str) -> Option<Vec<String>>,
) -> Result<Library, DataError> {
    let mut shared = Shared::load(vanilla_dir)?;
    shared.follow(merged);
    Ok(Library::new(
        Arc::new(shared),
        WorldgenData::new(vanilla_dir),
    ))
}

/// Makes `library` the one that [`library_of`] answers with for as long as it is held.
pub(crate) fn keep_library(vanilla_dir: &Path, library: &Arc<Library>) {
    LIBRARIES.put(vanilla_dir.to_path_buf(), library);
}

/// Terrain chunks and the decoration written into them.
pub struct FeatureWorld {
    terrain: TerrainGenerator,
    decorator: Decorator,
    region: Region,
    /// The distinct biomes of each generated chunk.
    biomes: BTreeMap<(i32, i32), Vec<Arc<str>>>,
    decorated: BTreeSet<(i32, i32)>,
    /// The structures of the seed, in a world that has them.
    structures: Option<Arc<WorldStructures>>,
    /// The state buffers of forgotten chunks, for the next ones ([`Self::spare_states`]).
    spare: Vec<Vec<Narrow>>,
}

impl FeatureWorld {
    /// Makes the world one with structures: the terrain adapts around them and decoration
    /// places their pieces.
    pub fn set_structures(&mut self, structures: Arc<WorldStructures>) {
        self.structures = Some(structures);
    }

    /// The chunks that the last call worked on.
    #[must_use]
    pub fn region(&self) -> &Region {
        &self.region
    }

    /// The decorator.
    #[must_use]
    pub fn decorator(&self) -> &Decorator {
        &self.decorator
    }

    fn ensure_terrain(&mut self, pos: (i32, i32)) -> Result<(), DataError> {
        if self.region.chunk(pos).is_some() {
            return Ok(());
        }
        let beard = match &self.structures {
            Some(s) => {
                let near = s.references(&self.terrain, pos)?;
                Beardifier::for_chunk(s.catalog(), &near, pos)
            }
            None => None,
        };
        let (buffer, biomes) = self
            .terrain
            .generate_bearded(pos.0, pos.1, beard.as_ref())?;
        self.insert_terrain(pos, &buffer, biomes);
        Ok(())
    }

    fn insert_terrain(&mut self, pos: (i32, i32), buffer: &ChunkBuffer, biomes: Arc<ChunkBiomes>) {
        let chunk = self.undecorated(pos, buffer, biomes);
        self.insert_chunk(pos, chunk);
    }

    fn insert_chunk(&mut self, pos: (i32, i32), chunk: ChunkData) {
        self.biomes.insert(pos, chunk.biomes().distinct());
        self.region.insert(pos, chunk);
    }

    /// The terrain generator under the decoration.
    #[must_use]
    pub fn terrain(&self) -> &TerrainGenerator {
        &self.terrain
    }

    /// Generates and decorates chunk `(cx, cz)` and everything it needs: the terrain of the 5 by 5
    /// chunks around it and the decoration of the 3 by 3 chunks around it, which writes into it.
    ///
    /// # Errors
    /// When the data of a feature is missing or malformed.
    pub fn generate(&mut self, cx: i32, cz: i32) -> Result<(), DataError> {
        for dz in -2..=2 {
            for dx in -2..=2 {
                self.ensure_terrain((cx + dx, cz + dz))?;
            }
        }
        // Blobs that cross a chunk border depend on which chunk decorates first.
        for (dx, dz) in LONE {
            self.decorate_chunk(cx + dx, cz + dz)?;
        }
        // Every chunk that writes into this one has decorated, so it is promoted to full.
        promote(&mut self.region, (cx, cz));
        Ok(())
    }

    /// Decorates chunk `(cx, cz)` once, over the terrain of the 3 by 3 chunks around it, which it
    /// reads and writes. A caller that replays another order than [`Self::generate`]'s calls this.
    ///
    /// # Errors
    /// When the data of a feature is missing or malformed.
    pub fn decorate_chunk(&mut self, cx: i32, cz: i32) -> Result<(), DataError> {
        if self.decorated.contains(&(cx, cz)) {
            return Ok(());
        }
        for oz in -1..=1 {
            for ox in -1..=1 {
                self.ensure_terrain((cx + ox, cz + oz))?;
            }
        }
        let mut distinct: Vec<Arc<str>> = Vec::new();
        for oz in -1..=1 {
            for ox in -1..=1 {
                add_distinct(&mut distinct, &self.biomes[&(cx + ox, cz + oz)]);
            }
        }
        self.region.gather_notes((cx, cz));
        let placed = match &self.structures {
            Some(s) => s.placed(&self.terrain, (cx, cz))?,
            None => Vec::new(),
        };
        self.decorator
            .decorate(&mut self.region, (cx, cz), &distinct, &placed)?;
        self.decorated.insert((cx, cz));
        Ok(())
    }

    /// Drops the chunks that `keep` refuses, with what is known about them.
    pub fn retain(&mut self, keep: impl Fn((i32, i32)) -> bool) {
        self.region.retain(&keep);
        self.biomes.retain(|p, _| keep(*p));
        self.decorated.retain(|p| keep(*p));
    }

    /// The block state at a position of a generated chunk.
    #[must_use]
    pub fn block(&self, x: i32, y: i32, z: i32) -> &str {
        self.region.shared.registry.name(self.region.get(x, y, z))
    }

    /// The state at a position.
    #[must_use]
    pub fn state(&self, x: i32, y: i32, z: i32) -> State {
        self.region.get(x, y, z)
    }

    /// The registry.
    #[must_use]
    pub fn registry(&self) -> &StateRegistry {
        &self.region.shared.registry
    }

    /// Drops chunks that are no longer needed, keeping the 13 by 13 chunks around `(cx, cz)`.
    pub fn retain_near(&mut self, (cx, cz): (i32, i32)) {
        self.retain(|p| (p.0 - cx).abs() <= 6 && (p.1 - cz).abs() <= 6);
    }
}
