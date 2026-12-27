//! From the generator's blocks and biome names to the chunk model's IDs, a whole chunk
//! section at a time.

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::{BiomeRegistry, Chunk, HeightmapKind, PaletteKind, PalettedContainer};

use crate::biome::ChunkBiomes;
use crate::features::Heightmap;

/// The chunk model's heightmaps and the vanilla predicate of each.
pub(super) const MAPS: [(HeightmapKind, Heightmap); 6] = [
    (HeightmapKind::WorldSurfaceWg, Heightmap::WorldSurfaceWg),
    (HeightmapKind::WorldSurface, Heightmap::WorldSurface),
    (HeightmapKind::OceanFloorWg, Heightmap::OceanFloorWg),
    (HeightmapKind::OceanFloor, Heightmap::OceanFloor),
    (HeightmapKind::MotionBlocking, Heightmap::MotionBlocking),
    (
        HeightmapKind::MotionBlockingNoLeaves,
        Heightmap::MotionBlockingNoLeaves,
    ),
];

/// Marks a noise biome that the registry does not know; an error only when a block has it.
const UNKNOWN: u32 = u32::MAX;

/// The registry ID of each noise biome around the chunk, [`UNKNOWN`] for a name that the
/// registry does not have.
fn biome_ids(biomes: &ChunkBiomes, registry: &BiomeRegistry) -> Vec<u32> {
    let mut known: Vec<(&Arc<str>, u32)> = Vec::new();
    let mut last: Option<(&Arc<str>, u32)> = None;
    biomes
        .noise_biomes()
        .iter()
        .map(|name| {
            if let Some((_, id)) = last.filter(|(n, _)| Arc::ptr_eq(n, name)) {
                return id;
            }
            let found = known
                .iter()
                .find(|(n, _)| ***n == **name)
                .map(|(_, id)| *id);
            let id = found.unwrap_or_else(|| {
                let id = registry.id(name).unwrap_or(UNKNOWN);
                known.push((name, id));
                id
            });
            last = Some((name, id));
            id
        })
        .collect()
}

/// Writes the states that `fill` gives for each chunk section that lies whole inside
/// `heights`: the one that starts at height `y0`, indexed `(y * 16 + z) * 16 + x`. `air`
/// leaves the block that the chunk had.
pub(super) fn sections_into(
    chunk: &mut Chunk,
    heights: core::ops::RangeInclusive<i32>,
    air: u32,
    mut fill: impl FnMut(i32, &mut [u32]) -> Result<(), String>,
) -> Result<(), String> {
    let mut ids = vec![0_u32; 4096];
    let mut section_y = chunk.dimension.min_y;
    for section in &mut chunk.sections {
        let y0 = section_y;
        section_y += 16;
        if y0 < *heights.start() || y0 + 15 > *heights.end() {
            continue;
        }
        fill(y0, &mut ids)?;
        let single = section.blocks.kind() == PaletteKind::Single;
        let kept = single.then(|| section.blocks.get(0));
        // All air over one kept state: the section already holds the outcome.
        if single && ids.iter().all(|id| *id == air) {
            continue;
        }
        for (i, slot) in ids.iter_mut().enumerate() {
            if *slot == air {
                *slot = kept.unwrap_or_else(|| section.blocks.get(i));
            }
        }
        section.blocks.set_all(&ids);
    }
    Ok(())
}

/// Writes the block biomes of a generated chunk into `chunk`. They cover the whole dimension,
/// which can be higher than the noise (the Nether). A chunk of one biome allocates nothing.
pub(super) fn biomes(
    chunk: &mut Chunk,
    biomes: &ChunkBiomes,
    registry: &BiomeRegistry,
) -> Result<(), String> {
    // Most chunks lie inside one biome: then no block needs the search for its nearest.
    let noise = biomes.noise_biomes();
    let uniform = noise.first().filter(|first| {
        noise
            .iter()
            .all(|name| Arc::ptr_eq(name, first) || **name == ***first)
    });
    if let Some(name) = uniform {
        let id = registry
            .id(name)
            .ok_or_else(|| unknown_biome(biomes, registry))?;
        for section in &mut chunk.sections {
            section.biomes = PalettedContainer::filled(section.biomes.strategy(), id);
        }
        return Ok(());
    }
    mixed_biomes(chunk, biomes, registry)
}

/// [`biomes`] for a chunk near more than one biome, of which a section can still have one.
fn mixed_biomes(
    chunk: &mut Chunk,
    biomes: &ChunkBiomes,
    registry: &BiomeRegistry,
) -> Result<(), String> {
    let (x0, z0) = (chunk.pos.x * 16, chunk.pos.z * 16);
    let noise_ids = biome_ids(biomes, registry);
    let mut ids = vec![0_u32; 4096];
    let mut section_y = chunk.dimension.min_y;
    for section in &mut chunk.sections {
        let y0 = section_y;
        section_y += 16;
        if biomes.covers(y0) {
            biomes.fill_section(y0, &noise_ids, &mut ids);
        } else {
            each_biome(biomes, registry, (x0, y0, z0), &mut ids);
        }
        if ids.contains(&UNKNOWN) {
            return Err(unknown_biome(biomes, registry));
        }
        match ids.first() {
            Some(&first) if ids.iter().all(|id| *id == first) => {
                section.biomes = PalettedContainer::filled(section.biomes.strategy(), first);
            }
            _ => section.biomes.set_all(&ids),
        }
    }
    Ok(())
}

/// The biome of each block of a chunk section that the table of `biomes` does not cover
/// whole: a block at a time, with the height clamped as `ChunkBiomes::biome` does.
fn each_biome(
    biomes: &ChunkBiomes,
    registry: &BiomeRegistry,
    low: (i32, i32, i32),
    ids: &mut [u32],
) {
    for (i, slot) in (0_i32..).zip(ids) {
        let name = biomes.biome(low.0 + (i & 15), low.1 + (i >> 8), low.2 + ((i >> 4) & 15));
        *slot = registry.id(&name).unwrap_or(UNKNOWN);
    }
}

fn unknown_biome(biomes: &ChunkBiomes, registry: &BiomeRegistry) -> String {
    let name = biomes
        .noise_biomes()
        .iter()
        .find(|name| registry.id(name).is_none());
    format!("unknown biome {}", name.map_or("", |n| &**n))
}
