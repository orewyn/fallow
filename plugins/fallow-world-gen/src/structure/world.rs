//! The structures of one world: which starts each chunk has, and which starts reach it.

use crate::sync::{OnceLock, RefCell};
use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;

use super::data::{Adaptation, Catalog};
use super::geom::BBox;
use super::heights::Heights;
use super::library::Library;
use super::piece::{AfterPlace, StructurePiece};
use super::placement::{Grid, PlacementQuery};
use super::rings::Rings;
use crate::biome::BiomeFilter;
use crate::data::DataError;
use crate::terrain::TerrainGenerator;

/// How far, in chunks, a start can reach (`createReferences`).
const REACH: i32 = 8;

/// Chunks whose starts are kept before the far ones are dropped.
const CACHED_CHUNKS: usize = 8192;

/// How far, in chunks, the kept starts are from the newest one after a drop. The square
/// holds fewer than [`CACHED_CHUNKS`] chunks, so a drop always makes room.
const KEPT: u32 = 32;

/// One structure start.
#[derive(Debug)]
pub struct Start {
    /// Index into [`Catalog::sets`].
    pub set: usize,
    /// Index into [`Catalog::structures`].
    pub structure: usize,
    /// The chunk it starts in.
    pub chunk: (i32, i32),
    /// The pieces, in vanilla's order; the types not ported yet have none.
    pub pieces: Vec<Arc<dyn StructurePiece>>,
    /// What the structure does once its pieces are placed in a chunk.
    pub after_place: Option<Arc<dyn AfterPlace>>,
    /// The box as the start was made: vanilla keeps it though pieces may move later.
    pub(super) bounds: OnceLock<Option<BBox>>,
}

impl Start {
    /// The boxes of all pieces.
    pub fn piece_boxes(&self) -> impl Iterator<Item = BBox> + '_ {
        self.pieces.iter().map(|p| p.bounding_box())
    }

    /// `getBoundingBox`: around all pieces, grown by 12 where the terrain adapts; `None`
    /// without pieces.
    #[must_use]
    pub fn bounding_box(&self, catalog: &Catalog) -> Option<BBox> {
        *self.bounds.get_or_init(|| {
            let all = self.piece_boxes().reduce(BBox::union)?;
            let adapts = catalog.structures.get(self.structure)?.adaptation != Adaptation::None;
            Some(if adapts { all.inflated(12) } else { all })
        })
    }
}

type ChunkStarts = Arc<[Arc<Start>]>;

/// The structures of one seed. It is not shared between threads.
pub struct WorldStructures {
    pub(super) catalog: Arc<Catalog>,
    pub(super) library: Library,
    pub(super) heights: Heights,
    pub(super) filters: RefCell<BTreeMap<usize, Arc<BiomeFilter>>>,
    rings: RefCell<BTreeMap<usize, Option<Arc<Rings>>>>,
    starts: RefCell<BTreeMap<(i32, i32), ChunkStarts>>,
    /// What [`Self::references_shared`] found, for chunks whose starts are all kept.
    references: RefCell<BTreeMap<(i32, i32), ChunkStarts>>,
    /// The sets that the dimension can have, found once.
    possible_sets: OnceLock<Vec<usize>>,
    /// Shared by every chunk without starts or references.
    none: ChunkStarts,
}

impl WorldStructures {
    /// The structures of the data in `catalog`.
    #[must_use]
    pub fn new(catalog: Arc<Catalog>) -> Self {
        Self {
            library: Library::new(catalog.root.clone()),
            catalog,
            heights: Heights::default(),
            filters: RefCell::default(),
            rings: RefCell::default(),
            starts: RefCell::default(),
            references: RefCell::default(),
            possible_sets: OnceLock::new(),
            none: Arc::from(Vec::new()),
        }
    }

    /// The data.
    #[must_use]
    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    /// The ring positions of set `set`, made once; `None` for other placements.
    #[must_use]
    pub fn rings(&self, terrain: &TerrainGenerator, set: usize) -> Option<Arc<Rings>> {
        if let Some(r) = self.rings.borrow().get(&set) {
            return r.clone();
        }
        let made = match self.catalog.sets.get(set).map(|s| &s.placement.grid) {
            Some(Grid::Rings {
                distance,
                spread,
                count,
                preferred,
            }) => {
                let shape = (*distance, *spread, *count);
                Some(Arc::new(Rings::new(terrain.ring_seed(), shape, preferred)))
            }
            _ => None,
        };
        self.rings.borrow_mut().insert(set, made.clone());
        made
    }

    /// Whether the placement of set `set` proposes `chunk`, before biomes.
    #[must_use]
    pub fn is_structure_chunk(
        &self,
        terrain: &TerrainGenerator,
        set: usize,
        chunk: (i32, i32),
    ) -> bool {
        let on_ring =
            |s: usize, at: (i32, i32)| self.rings(terrain, s).is_some_and(|r| r.holds(terrain, at));
        PlacementQuery {
            catalog: &self.catalog,
            seed: terrain.seed(),
            on_ring: &on_ring,
        }
        .is_structure_chunk(set, chunk)
    }

    /// The starts of every set in `chunk`.
    ///
    /// # Errors
    /// When the data is malformed.
    pub fn starts(
        &self,
        terrain: &TerrainGenerator,
        chunk: (i32, i32),
    ) -> Result<Arc<[Arc<Start>]>, DataError> {
        if let Some(found) = self.starts.borrow().get(&chunk) {
            return Ok(Arc::clone(found));
        }
        // Most sets of the catalog belong to other dimensions: ask that once, not per chunk.
        let sets = self.possible_sets.get_or_init(|| {
            (0..self.catalog.sets.len())
                .filter(|&set| self.possible(terrain, set))
                .collect()
        });
        let mut out = Vec::new();
        for &set in sets {
            if let Some(start) = self.start(terrain, set, chunk)? {
                out.push(Arc::new(start));
            }
        }
        let out = self.shared(out);
        self.keep(chunk, &out);
        Ok(out)
    }

    fn shared(&self, starts: Vec<Arc<Start>>) -> ChunkStarts {
        if starts.is_empty() {
            Arc::clone(&self.none)
        } else {
            starts.into()
        }
    }

    /// Caches the starts of `chunk`. A full cache drops the chunks far from it, and the
    /// references that could name a dropped start.
    fn keep(&self, chunk: (i32, i32), starts: &ChunkStarts) {
        let mut cache = self.starts.borrow_mut();
        if cache.len() >= CACHED_CHUNKS {
            let within = |&(x, z): &(i32, i32), far: u32| {
                x.abs_diff(chunk.0) <= far && z.abs_diff(chunk.1) <= far
            };
            cache.retain(|at, _| within(at, KEPT));
            let reach = REACH.unsigned_abs();
            self.references
                .borrow_mut()
                .retain(|at, _| within(at, KEPT - reach));
        }
        cache.insert(chunk, Arc::clone(starts));
    }

    /// The starts whose box reaches `chunk` (`createReferences`). Starts without pieces are
    /// not among them.
    ///
    /// # Errors
    /// When the data is malformed.
    pub fn references(
        &self,
        terrain: &TerrainGenerator,
        chunk: (i32, i32),
    ) -> Result<Vec<Arc<Start>>, DataError> {
        Ok(self.references_shared(terrain, chunk)?.to_vec())
    }

    /// [`Self::references`] without a copy of the list; the scan is made once per chunk.
    ///
    /// # Errors
    /// When the data is malformed.
    pub fn references_shared(
        &self,
        terrain: &TerrainGenerator,
        (cx, cz): (i32, i32),
    ) -> Result<Arc<[Arc<Start>]>, DataError> {
        if let Some(found) = self.references.borrow().get(&(cx, cz)) {
            return Ok(Arc::clone(found));
        }
        let mut out = Vec::new();
        for x in cx - REACH..=cx + REACH {
            for z in cz - REACH..=cz + REACH {
                for start in self.starts(terrain, (x, z))?.iter() {
                    let reaches = start
                        .bounding_box(&self.catalog)
                        .is_some_and(|b| b.meets_chunk(cx, cz, 0));
                    if reaches {
                        out.push(Arc::clone(start));
                    }
                }
            }
        }
        let out = self.shared(out);
        self.references
            .borrow_mut()
            .insert((cx, cz), Arc::clone(&out));
        Ok(out)
    }
}
